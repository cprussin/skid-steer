//! The skid steer's control logic, free of hardware and clocks so it can be
//! tested on any machine.
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

pub mod battery;
pub mod controller;
pub mod drive;
pub mod lights;
pub mod servo;
