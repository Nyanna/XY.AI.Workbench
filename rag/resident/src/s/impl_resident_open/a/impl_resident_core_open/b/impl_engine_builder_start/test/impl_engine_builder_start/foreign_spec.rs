use crate::g::task_spec::TaskSpec;
use crate::g::task_spec::TaskSpec::Other;
use std::string::ToString;

pub(crate) fn foreign_spec() -> TaskSpec {
    Other {
        kind: "ocr".to_string(),
    }
}
