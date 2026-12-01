use crate::d::queue::Queue;
use crate::f::task::Task;
use crate::b::task_meta::TaskMeta;

pub(crate) type TaskQueue<D, T, E> = Queue<TaskMeta, Task<D, T, E>, (), ()>;
