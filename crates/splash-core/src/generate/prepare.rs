//! Blocking model preparation and the adapter between a chat matcher and
//! the engine's request-local mask protocol.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use splash_chat::document::{DocumentError, Documents};
use splash_chat::{
    ConstraintFactory, ConstraintMatcher, MediaOptions, ModelFiles, PreparedConversation,
    PreparedImage,
};
use splash_engine::{
    GenerationImage, GenerationOptions, GenerationRequest, MaskError, MaskInput, MaskProvider,
    MaskRows, Priority, ReadyInfo, ThinkingBudget,
};

use super::project::Output;
use super::{Job, chat_request_error, to_engine_sampling};
use crate::stream::deadline_error;
use crate::{
    ChatMessage, ChatRequest, ContentPart, Conversation, Error, Observation, RequestObserver,
};

pub(super) struct Model {
    files: ModelFiles,
    salt: u128,
    factory: Mutex<Option<(ReadyInfo, Arc<ConstraintFactory>)>>,
}

pub(super) struct Prepared {
    pub(super) request: GenerationRequest,
    pub(super) options: GenerationOptions,
    pub(super) output: Output,
    pub(super) image_source_bytes: usize,
}

impl Model {
    pub(super) fn new(files: ModelFiles, salt: u128) -> Self {
        Self { files, salt, factory: Mutex::new(None) }
    }

    // Build the trie once, lazily, for the currently serving child. No
    // asynchronous task takes this lock or waits for syntax compilation.
    fn factory(&self, ready: &ReadyInfo) -> Result<Arc<ConstraintFactory>, Error> {
        let mut slot = self.factory.lock().map_err(|_| Error::ConstraintFailed)?;
        if let Some((profile, factory)) = &*slot
            && profile == ready
        {
            return Ok(Arc::clone(factory));
        }
        let factory = self.files
            .constraint_factory(ready.vocabulary_size, &ready.stop_tokens, ready.mask_rows)
            .map_err(chat_request_error)?;
        let factory = Arc::new(factory);
        *slot = Some((ready.clone(), Arc::clone(&factory)));
        Ok(factory)
    }

    pub(super) fn prepare(
        &self,
        request: ChatRequest,
        ready: &ReadyInfo,
        job: &Job,
    ) -> Result<Prepared, Error> {
        let mut conversation = request.into_conversation()?;
        expand_documents(&mut conversation, job)?;
        let cancelled = || job.check().is_err();
        let mut observe = |event| job.hooks.emit(Observation::Media(event));
        let mut media = MediaOptions {
            vision: ready.vision,
            max_context: ready.max_context_tokens,
            cancelled: &cancelled,
            observe: Some(&mut observe),
            ..MediaOptions::default()
        };
        let observer = job.hooks.observer.as_deref();
        let prepared = self.files.prepare_with_media(
            &conversation,
            &mut media,
            |text, prepared| {
                if let Some(observer) = observer {
                    observer.rendered(text, prepared);
                }
            },
        ).map_err(chat_request_error)?;
        let image_source_bytes = image_source_bytes(&conversation)?;
        drop(conversation);
        job.check()?;
        let max_output_tokens = prepared.prompt
            .output_budget(ready.max_context_tokens)
            .map_err(chat_request_error)?;
        let (masks, tail) = if prepared.constraints.requires_masks() {
            let factory = self.factory(ready)?;
            job.check()?;
            let (matcher, tail) = factory.start_cancellable(&prepared, &job.cancelled)
                .map_err(chat_request_error)?
                .ok_or(Error::ConstraintFailed)?;
            let provider = Masks { matcher, observer: job.hooks.observer.clone() };
            (Some(Box::new(provider) as Box<dyn MaskProvider>), Some(tail))
        } else {
            (None, None)
        };
        let thinking_budget = thinking_budget(&prepared, max_output_tokens);
        let projector = self.files.output_projector(&prepared, splash_chat::OutputMode::Chat);
        let output = Output::new(projector, prepared.constraints, tail, &ready.stop_tokens);
        let prompt = prepared.prompt;
        let request = GenerationRequest {
            prompt_tokens: prompt.tokens,
            max_output_tokens,
            sampling: to_engine_sampling(prompt.sampling),
            seed: prompt.sampling.seed,
            generation_prompt_tokens: prompt.generation_prompt_tokens,
            head_tokens: prompt.head_tokens,
            cache_salt: self.salt,
            priority: Priority::Normal,
            // Replaced with the remaining invocation budget at submission.
            deadline: Duration::ZERO,
        };
        let options = GenerationOptions {
            images: prepared.images.into_iter().map(image).collect(),
            masks,
            thinking_budget,
            ignore_end_of_sequence: prepared.ignore_eos,
            observer: observer.and_then(RequestObserver::frames),
            rejection: observer.and_then(RequestObserver::rejections),
            ..GenerationOptions::default()
        };
        Ok(Prepared { request, options, output, image_source_bytes })
    }
}

// Count URLs in the same order as media preparation, including repeated
// occurrences. After this worker returns only the processed RGB is available.
fn image_source_bytes(conversation: &Conversation) -> Result<usize, Error> {
    let mut total = 0usize;
    for message in &conversation.messages {
        let parts = match message {
            ChatMessage::User(parts) | ChatMessage::Tool { content: parts, .. } => parts,
            _ => continue,
        };
        for part in parts {
            if let ContentPart::Image(url) = part {
                total = total.checked_add(url.len()).ok_or(Error::EngineBusy {
                    retry_after_seconds: crate::error::BUSY_RETRY_SECONDS,
                })?;
            }
        }
    }
    Ok(total)
}

fn expand_documents(conversation: &mut Conversation, job: &Job) -> Result<(), Error> {
    let mut documents = job.hooks.observer.as_deref()
        .and_then(RequestObserver::documents)
        .map(Documents::observed)
        .unwrap_or_default();
    for message in &mut conversation.messages {
        let parts = match message {
            ChatMessage::User(parts) | ChatMessage::Tool { content: parts, .. } => parts,
            _ => continue,
        };
        if !parts.iter().any(|part| matches!(part, ContentPart::Pdf(_))) {
            continue;
        }
        for part in std::mem::take(parts) {
            if let ContentPart::Pdf(encoded) = part {
                job.check()?;
                let pages = documents.extract_observed(
                    &encoded,
                    Some(job.deadline.into_std()),
                    &|| job.check().is_err(),
                    &|event| job.hooks.emit(Observation::Media(event)),
                ).map_err(|error| match error {
                    DocumentError::Unavailable => Error::DocumentUnavailable,
                    DocumentError::Timeout => deadline_error(),
                    DocumentError::Cancelled => Error::Stopped,
                    DocumentError::Invalid | DocumentError::Limit => Error::InvalidRequest {
                        field: "messages".to_owned(),
                        message: error.to_string(),
                    },
                })?;
                for page in pages {
                    parts.extend(page.into_parts());
                }
            } else {
                parts.push(part);
            }
        }
    }
    Ok(())
}

fn image(image: PreparedImage) -> GenerationImage {
    GenerationImage {
        offset: image.offset,
        tokens: image.tokens,
        grid_height: image.grid_height,
        grid_width: image.grid_width,
        digest_lo: image.digest_lo,
        digest_hi: image.digest_hi,
        pixels: image.pixels,
    }
}

// Qwen's generation prefix opens thinking. Mirror server/backend.py's
// proportional cap when the context leaves less room than requested.
fn thinking_budget(input: &PreparedConversation, maximum: u32) -> Option<ThinkingBudget> {
    const THINK_END: u32 = 248069;
    const CALL_OPEN: u32 = 248058;
    let budget = u64::from(input.thinking_token_budget?);
    let available = u64::from(maximum);
    let tokens = match input.prompt.max_output_tokens {
        Some(requested) => (budget * available)
            .checked_div(u64::from(requested).min(budget + available))?,
        None => budget,
    };
    if tokens >= available {
        return None;
    }
    Some(ThinkingBudget {
        tokens: u32::try_from(tokens).ok()?,
        end: vec![THINK_END],
        also_ends: if input.policy.allowed().next().is_some() { CALL_OPEN } else { THINK_END },
        start: Vec::new(),
    })
}

struct Masks {
    matcher: ConstraintMatcher,
    observer: Option<Arc<dyn RequestObserver>>,
}

impl MaskProvider for Masks {
    fn compute(&mut self, input: MaskInput<'_>) -> Result<MaskRows, MaskError> {
        let rows = self.matcher.compute(splash_chat::MaskInput {
            committed: input.committed,
            simulation_tokens: input.simulation_tokens,
            parents: input.parents,
            words_per_mask: input.words_per_mask,
            max_forced: input.max_forced,
            cancelled: input.cancelled,
        }).map_err(|_| MaskError)?;
        if let Some(observer) = &self.observer {
            for (row, (&available, run)) in rows.forced_lengths.iter().zip(&rows.forced).enumerate() {
                observer.observe(Observation::ForcedRun {
                    row,
                    available,
                    limit: input.max_forced,
                    capped: run.len(),
                });
            }
        }
        Ok(MaskRows { words: rows.words, forced: rows.forced })
    }
}
