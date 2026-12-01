// Copyright (c) 2025 vivo Mobile Communication Co., Ltd.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Architecture backend for the RV64-only line.
//!
//! Upstream BlueKernel ships `arm`, `aarch64` and `riscv` backends side by
//! side and selects one with `#[cfg(target_arch)]`.  This line keeps only
//! the RISC-V backend and only builds for `riscv64`; the `riscv32` half of
//! the shared backend has been folded away so the backend can evolve
//! towards S-mode / MMU without carrying 32-bit constraints.
#[cfg(target_arch = "riscv64")]
pub mod riscv;
#[cfg(target_arch = "riscv64")]
pub use riscv::*;
