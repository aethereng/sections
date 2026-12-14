//! Tests of the builders: the I, channel, tube, circle and cold-formed C sections, their closed
//! forms against oracles, and the refusals.
use super::*;

use std::f64::consts::PI;

use crate::exact::Exact;
use crate::shape_builders::tube_closed_forms;

mod builders_and_oracles;
