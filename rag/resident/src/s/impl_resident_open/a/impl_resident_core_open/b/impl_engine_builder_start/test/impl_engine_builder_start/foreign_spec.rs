use crate::g::task_spec::TaskSpec;
use std::string::ToString;
use crate::g::task_spec::TaskSpec::Other;

pub(crate) fn foreign_spec() -> TaskSpec {
    Other {
        kind: "ocr".to_string(),
    }
}
