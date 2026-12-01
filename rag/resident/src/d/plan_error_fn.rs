use crate::c::plan_error::PlanError;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::sync::Arc;

pub(crate) type PlanErrorFn<E> = Arc<dyn Fn(&PlanError) -> E + Send + Sync>;
