#[derive(Debug)]
pub(crate) enum ExpandErrorProcessor<PE> {
    Planner(PE),
}
