use crate::a::entry_id::EntryId;
use crate::g::resident_task_handle::ResidentTaskHandle;
use crate::a::task_result_kind::TaskResultKind;

pub(crate) type PendingWrite = (EntryId, TaskResultKind, ResidentTaskHandle, u64);
