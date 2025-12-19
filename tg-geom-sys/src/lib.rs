//! Low-level FFI bindings for the TG geometry library.
//!
//! For a safe Rust API, use `tg-geom` instead.

#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(non_snake_case)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
