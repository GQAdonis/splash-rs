//! Decode only native commits. Native completion, grammar reconciliation
//! and optional postvalidation must all agree before publishing success.

use std::sync::Arc;

use futures::StreamExt;
use splash_chat::{
    ConstraintPlan, ConstraintTail, GenerationEnd, OutputDelta, OutputFinish, OutputProjector,
    pattern::Budget,
};
use splash_engine::{Finish, RequestEvent, RequestStream};

use super::{Job, chat_request_error, engine_error};
use crate::stream::EventSender;
use crate::{
    Completion, CompletionTokenDetails, Error, Event, FinishReason, Observation, PromptTokenDetails,
    RequestObserver, Timings, Usage, WorkerStage,
};

pub(super) struct Output {
    projector: OutputProjector,
    constraints: ConstraintPlan,
    tail: Option<ConstraintTail>,
    committed: Vec<u32>,
    stops: Vec<u32>,
    held: Vec<OutputDelta>,
}

impl Output {
    pub(super) fn new(
        projector: OutputProjector,
        constraints: ConstraintPlan,
        tail: Option<ConstraintTail>,
        stops: &[u32],
    ) -> Self {
        Self {
            projector,
            constraints,
            tail,
            committed: Vec::new(),
            stops: stops.to_vec(),
            held: Vec::new(),
        }
    }

    pub(super) async fn drive(
        mut self,
        mut stream: RequestStream,
        sender: &EventSender,
        job: &Arc<Job>,
    ) -> Result<Completion, Error> {
        let mut cached = 0;
        let mut first_delivery = None;
        loop {
            // Neither poll consumes data until ready. Exiting this loop
            // drops the stream, cancelling any still-live engine request.
            let event = tokio::select! {
                biased;
                () = sender.closed() => return Err(Error::Stopped),
                event = stream.next() => event.ok_or(Error::Stopped)?,
            };
            match event {
                RequestEvent::Started { matched_prompt_tokens } => cached = matched_prompt_tokens,
                RequestEvent::Tokens(tokens) => {
                    first_delivery.get_or_insert(tokens.len());
                    if self.projector.matched_stop() {
                        continue;
                    }
                    let (next, deltas) = job.run(WorkerStage::Project, move |job| {
                        let deltas = self.push(tokens, job)?;
                        Ok((self, deltas))
                    }).await?;
                    self = next;
                    if self.projector.matched_stop() {
                        stream.stop();
                    }
                    send(sender, deltas).await?;
                }
                RequestEvent::Done(done) => {
                    let (deltas, completion) = job.run(WorkerStage::Finalize, move |job| {
                        self.finish(done, cached, first_delivery, job)
                    }).await?;
                    send(sender, deltas).await?;
                    return Ok(completion);
                }
                RequestEvent::Failed(error) => return Err(engine_error(error)),
            }
        }
    }

    fn push(&mut self, mut tokens: Vec<u32>, job: &Job) -> Result<Vec<OutputDelta>, Error> {
        // The matcher needs the unfiltered sequence, including any EOS.
        // The projector sees control tokens for reasoning and tools only.
        if self.tail.is_some() {
            self.committed.extend_from_slice(&tokens);
        }
        tokens.retain(|token| !self.stops.contains(token));
        let mut deltas = Vec::new();
        // The engine can merge a consumer's entire backlog into one batch.
        // Revisit cancellation between bounded runs of tokenizer work.
        for chunk in tokens.chunks(64) {
            job.check()?;
            let events = self.projector.push_observed(chunk, |position, segment| {
                if let Some(observer) = &job.hooks.observer {
                    observer.decoded(position, segment);
                }
            }).map_err(chat_request_error)?;
            if self.constraints.structured() {
                self.held.extend(events);
            } else {
                deltas.extend(events);
            }
            if self.projector.matched_stop() {
                break;
            }
        }
        Ok(deltas)
    }

    fn finish(
        mut self,
        done: splash_engine::Completion,
        cached: u32,
        first_delivery: Option<usize>,
        job: &Job,
    ) -> Result<(Vec<OutputDelta>, Completion), Error> {
        // Native batches are nonempty. RequestStream merges adjacent
        // batches but never splits one, so only a singleton is conclusive.
        let first_batch = (first_delivery == Some(1)).then_some(1);
        let end = if self.projector.matched_stop() {
            GenerationEnd::Stopped
        } else {
            match done.finish {
                Finish::Stop => GenerationEnd::Natural,
                Finish::Length => GenerationEnd::Length,
                Finish::Cancelled => {
                    let cancelled = completion(done, cached, first_batch, 0, FinishReason::Cancelled);
                    return Ok((Vec::new(), cancelled));
                }
            }
        };
        let result = self.projector.finish(end).map_err(chat_request_error)?;
        job.hooks.emit(Observation::Projected {
            end,
            matched_stop: result.matched_stop,
            cut_in_call: result.cut_in_call,
            reasoning_tokens: result.reasoning_tokens,
        });
        job.check()?;
        if !result.matched_stop && let Some(tail) = self.tail {
            tail.finish(&self.committed, end, &job.cancelled).map_err(chat_request_error)?;
        }
        if self.constraints.structured() && result.natural_answer() {
            job.check()?;
            let observer = job.hooks.observer.as_deref();
            if let Some(observer) = observer {
                observer.validation_input(&result.output.content);
            }
            let budget = match observer.and_then(RequestObserver::patterns) {
                Some(patterns) => Budget::observed(job.limits, patterns),
                None => Budget::new(job.limits),
            }.with_cancellation(Arc::clone(&job.cancelled));
            self.constraints.validate_output(&result, budget).map_err(chat_request_error)?;
        }
        let reason = match result.output.finish {
            OutputFinish::Stop => FinishReason::Stop,
            OutputFinish::Length => FinishReason::Length,
            OutputFinish::ToolCalls => FinishReason::ToolCalls,
        };
        self.held.extend(result.final_deltas);
        let completion = completion(done, cached, first_batch, result.reasoning_tokens, reason);
        Ok((self.held, completion))
    }
}

async fn send(sender: &EventSender, deltas: Vec<OutputDelta>) -> Result<(), Error> {
    for delta in deltas {
        sender.send(Ok(Event::from(delta))).await.map_err(|_| Error::Stopped)?;
    }
    Ok(())
}

fn completion(
    done: splash_engine::Completion,
    cached_tokens: u32,
    first_token_batch_tokens: Option<u32>,
    reasoning_tokens: u32,
    finish_reason: FinishReason,
) -> Completion {
    let drafting = done.drafted_tokens > 0;
    Completion {
        finish_reason,
        usage: Usage {
            prompt_tokens: done.prompt_tokens,
            completion_tokens: done.completion_tokens,
            prompt_tokens_details: PromptTokenDetails { cached_tokens },
            completion_tokens_details: CompletionTokenDetails { reasoning_tokens },
        },
        timings: Timings {
            prefill_micros: done.prefill_micros,
            decode_micros: done.decode_micros,
            wall_micros: done.wall_micros,
            first_token_batch_tokens,
            drafted_tokens: drafting.then_some(done.drafted_tokens),
            accepted_draft_tokens: drafting.then_some(done.accepted_draft_tokens),
        },
    }
}
