//! Offline final-answer validation in a one-use process. One mutable budget
//! is shared by all pattern keywords, including those inside local references.

mod process;
mod trace;

pub use process::{ValidationEvent, run};
pub use trace::{PatternPoint, PatternReport, PatternSample};
pub(crate) use process::check;

use std::sync::{Arc, Mutex};

use jsonschema::{Keyword, ValidationError, Validator};
use serde_json::Value;

use crate::pattern::{Budget, Pattern};
use crate::{ChatError, schema};

type ActiveBudget = Arc<Mutex<Option<Budget>>>;

struct BoundedPattern {
    pattern: Pattern,
    active: ActiveBudget,
}

impl<'i> Keyword<'i> for BoundedPattern {
    fn validate(&self, instance: &'i Value) -> Result<(), ValidationError<'i>> {
        if self.is_valid(instance) {
            Ok(())
        } else {
            Err(ValidationError::custom("pattern validation failed"))
        }
    }

    fn is_valid(&self, instance: &'i Value) -> bool {
        let Some(text) = instance.as_str() else {
            return true;
        };
        let Ok(mut active) = self.active.lock() else {
            return false;
        };
        let Some(budget) = active.as_mut() else {
            return false;
        };
        budget.search(&self.pattern, text).unwrap_or(false)
    }
}

pub(crate) struct ResponseValidator {
    validator: Validator,
    active: ActiveBudget,
}

impl ResponseValidator {
    pub(crate) fn compile(schema: &Value) -> Result<Self, ChatError> {
        let active = Arc::new(Mutex::new(None));
        let shared = Arc::clone(&active);
        let validator = jsonschema::options()
            .offline()
            .with_keyword("pattern", move |_, value, _| {
                let expression = value
                    .as_str()
                    .ok_or_else(|| ValidationError::custom("invalid pattern"))?;
                let pattern = Pattern::compile(expression)
                    .map_err(|_| ValidationError::custom("unsupported pattern"))?;
                Ok(Box::new(BoundedPattern { pattern, active: Arc::clone(&shared) }))
            })
            .build(schema)
            .map_err(|_| schema::invalid_response())?;
        Ok(Self { validator, active })
    }

    pub(crate) fn validate(&mut self, text: &str, budget: Budget) -> Result<(), ChatError> {
        let value: Value = serde_json::from_str(text).map_err(|_| ChatError::OutputValidationFailed)?;
        *self.active.lock().map_err(|_| ChatError::OutputValidationFailed)? = Some(budget);
        let valid = self.validator.is_valid(&value);
        let remaining = self.active.lock().map_err(|_| ChatError::OutputValidationFailed)?.take();
        // A successful alternative cannot undo exhaustion in another branch.
        if valid && remaining.is_some_and(|budget| budget.failure().is_none()) {
            Ok(())
        } else {
            Err(ChatError::OutputValidationFailed)
        }
    }
}
