# RV64-only 拆分说明

> 本仓库是从 [`vivoblueos/kernel`](https://github.com/vivoblueos/kernel) `main`（快照 `33f8a512`，2026-11-30）拆出的 **RV64 单架构线**。
> 拆分目标：去掉 Arm / AArch64 / RV32 后端的维护负担，让 RISC-V 后端可以独立演进（S-mode / MMU / 进程隔离），不再受 32 位与多架构约束。

## 1. 拆分后的形态

| 维度 | 上游 main | 本线 |
| --- | --- | --- |
| 架构后端 | `arm` / `aarch64` / `riscv`（rv32+rv64 共用） | **仅 `riscv`，且只编译 `riscv64`** |
| 架构层代码 | 7,018 行（arm 1,538 + aarch64 5,480）+ riscv 875 | **riscv 464 行（已固化 64 位）** |
| 板级配置 | 12 块板 + host | **`qemu_riscv64` + `none`（host 单测）** |
| 驱动 | 含 Arm PL011 / CMSDK / GD32 / ESP32 / RP2350 | 仅保留 RV64 可用的 `ns16x50`、`i2c_dw` 与通用 trait |
| Adapter | cmsis / esp_radio_sys / thread_metric / common | **仅 `common`** |
| CI | 10 板矩阵 + ESP32C3 独立 job | **`qemu_riscv64` + `none`** |
| 代码规模 | 872 个 Rust 文件 / 268,089 行 | **852 个 / 253,481 行** |

## 2. 具体删除了什么

### 架构层

- `kernel/kernel/src/arch/aarch64/`（21 文件 / 5,480 行）：含 MMU、EL2 虚拟化、GICv3、vGIC。
- `kernel/kernel/src/arch/arm/`（6 文件 / 1,538 行）：含 MPU、Cortex-M 上下文切换。
- `kernel/kernel/src/arch/mod.rs`：只保留 `#[cfg(target_arch = "riscv64")] pub mod riscv;`。
- `kernel/scal/src/platform/{aarch64,cortex_m}.rs`：syscall 平台层只留 `riscv`。
- `kernel/arch/src/lib.rs` 与其 `riscv` 子模块**未改动**（本 crate 原本就只有 riscv）。

### `arch/riscv` 固化

`kernel/kernel/src/arch/riscv/mod.rs` 从 567 行减到 464 行，删除了 5 对 `target_pointer_width` 分支：

| 删除项 | 原 32 位实现 |
| --- | --- |
| `rv_save_context_prologue!` | `sw ra` |
| `rv_restore_context_epilogue!` | `lw ra` |
| `rv_restore_context!` | 30 条 `lw` |
| `rv_save_context!` | 30 条 `sw` |
| `Context` 对齐 | `repr(C, align(8))` |

保留 64 位实现（`sd`/`ld` + `align(16)`），并去掉了所有 `#[cfg(target_pointer_width = "64")]`（已无分支必要）。

> `trap.rs`（277 行）与 `irq.rs`（31 行）原本就无位数分支，未改动。

### 板级与构建

删除 11 块板的三处配置（`kernel/kernel/src/boards/<board>/`、`build/boards/<board>/` + `.gni`、`kernel/kconfig/config/<board>/`）：
`esp32c6_devkitc_1`、`gd32e507_eval`、`gd32vw553_eval`、`newlib_mps3_an547`、`qemu_mps2_an385`、`qemu_mps3_an547`、`qemu_riscv32`、`qemu_virt64_aarch64`、`raspberry_pico2_cortexm`、`rk3568`、`seeed_xiao_esp32c3`。

配套清理：
- `kernel/loader/BUILD.gn`：`_loader_unittest_boards` 收敛为 `["qemu_riscv64"]`，删除 aarch64 链接脚本分支。
- `.github/workflows/ci.yml`：删除 `build-esp32c3` job，矩阵收敛为 `qemu_riscv64` + `none`，Miri job 改用 `qemu_riscv64`。
- `tools/ci/run_profile.py`：`BOARDS` 与 `LINUX_ABI_BOARDS` 收敛。
- `kernel/.github/workflows/`：删除 `cross_repos_build.yml`、`reusable_cross_repos_build.yml`（单仓后无意义）。

### 驱动与 adapter

删除的驱动实现（`kernel/driver/src/`）：

| 模块 | 删除内容 | 归属 |
| --- | --- | --- |
| `uart` | `arm_pl011.rs`、`cmsdk.rs`、`esp32_usb_serial.rs`、`gd32e5x_uart.rs`、`gd32vw55x/` | Arm / ESP32 / GD32 |
| `clock_control` | `gd32_clock_control/`、`rpi_pico/` | GD32 / RP2350 |
| `gpio` / `i2c` / `spi` | `esp32_gpio.rs`、`esp32_i2c.rs`、`esp32_spi.rs` | ESP32 |
| `pinctrl` | `gd32_af.rs`、`gd32_afio.rs`、`rpi_pico.rs`、`esp32_pinctrl.rs` | GD32 / RP2350 / ESP32 |
| `interrupt_controller` / `systimer` / `power` | `esp32_intc.rs`、`esp32_sys_timer.rs`、`esp32c3_power_domain.rs` | ESP32 |
| `reset` / `rng` / `hwinfo` | `gd32_reset.rs`、`rpi_pico_reset.rs`、`esp32c*_rng.rs`、`esp32c*` | GD32 / RP2350 / ESP32 |

删除的 adapter / 示例：
- `kernel/adapter/cmsis/`（CMSIS-RTOS1/2 适配，含头文件）
- `kernel/adapter/esp_radio_sys/`（ESP32 Wi-Fi 适配）
- `kernel/adapter/thread_metric/`（Thread-Metric 基准，依赖 `arch::arm::Context`）
- `example/agent_loop/`、`example/wifi/`（ESP32 专属示例）
- `libs/librs/tests/linux_emulation_test/`（Arm 专属测试栈）

删除的内核内驱动：
- `kernel/kernel/src/net/link/esp32_wlan/`（3,582 行 ESP32 WLAN）
- `kernel/kernel/src/drivers/flash/{esp32_flash,esp32_rom,internal_flash,flash_mmap}.rs`
- `kernel/kernel/src/drivers/timer/gic.rs`、`kernel/kernel/src/devices/clock/{gic_generic_timer,systick}.rs`

### 代码层面对 Arm 的引用

- `boot.rs`：删除 `arch::aarch64::mmu::init_el1_runtime_linearmap()` 调用。
- `scheduler/mod.rs`：删除 `#[cfg(all(target_arch = "arm", use_mpu, mpu_stack_guard))]` 的 MPU 栈保护调用。
- `rsrt/lib.rs`：栈回溯的 `cfg(any(riscv32, riscv64, aarch64))` 简化为无条件。
- `loader/src/memory_mapper.rs`：对齐常量固化为非分页路径（16 字节），并留注释提示加 MMU 后改 4096。
- `loader/tests/inputs/no_std_app/src/main.rs`：去掉 Arm 回退分支。

## 3. 有意保留的遗留项

以下内容在本线不会编译，但保留以免引入无法验证的改动：

1. **通用 `target_pointer_width` 分支**（`config.rs`、`net/types.rs`、`sync/mutex.rs`、`devices/mod.rs` 等约 70 处）：这些是"32/64 位通用逻辑"，64 位分支正常生效；删除需逐处语义审查，收益低、风险高。
2. **`#[cfg(cortex_m)]` / `#[cfg(mpu_stack_guard)]` 死代码**：位于 `sync/semaphore.rs`、`sync/atomic_wait.rs`、`lib.rs` 的测试与 MPU 处理中，cfg 恒为 false，不参与编译。
3. **`build/toolchain/toolchain_info.gni` 中的 arm / aarch64 工具链定义**：未被选中即不生效，保留可降低构建模板改动风险。
4. **`libs/libc`**：完整保留 rust-lang/libc 的多架构支持，它不影响内核产物。
5. **`external/`**：未删减（含 CMSIS、quickjs、nuclei-sdk 等），由上游快照原样带入。
6. **`gen_esp32_qemu_runner` 条件分支**（`kernel/kernel/BUILD.gn`、`kernel/loader/tests/.../BUILD.gn`、`build/toolchain/blueos.gni`）：均包在 `if (defined(qemu_use_esp32_loader) && ...)` 里，`qemu_riscv64` 不定义该变量，走 `else` 分支，不参与构建。

## 4. 如何构建

本线未改动上游的构建体系，仍然是 **GN + Ninja + 定制 Rust 工具链**：

```bash
# 1. 先按上游文档准备好定制工具链（target: riscv64-vivo-blueos）
#    https://github.com/vivoblueos/book/blob/main/src/build-rust-toolchain.md

# 2. 生成构建目录（仅 qemu_riscv64）
gn gen out/qemu_riscv64.debug --args='board="qemu_riscv64" build_type="debug"'

# 3. 构建 + 跑测试
ninja -C out/qemu_riscv64.debug
ninja -C out/qemu_riscv64.debug check_all

# host 侧单测（不需要 RISC-V 工具链的部分）
gn gen out/none.debug --args='board="none" build_type="debug"'
ninja -C out/none.debug check_all
```

> **注意**：`external/` 已随仓库带入，但若从上游重新同步，需要补齐同版本 `external/`，否则 `gn gen` 会因 204 处 `//external/vendor/...` 静态引用失败。

## 5. 验证状态（重要）

| 项 | 状态 |
| --- | --- |
| `mod` 声明与文件一致性 | ✅ 236 个声明全部有对应文件 |
| 已删符号残留引用 | ✅ 0 处（`arch::aarch64`、`esp32_wlan`、`adapter::cmsis` 等全清） |
| GN 悬空路径 | ✅ 0 处（仅剩 `external/vendor` 与通配符，属正常） |
| 括号/结构平衡 | ✅ 改动文件全部平衡 |
| **完整编译** | ❌ **未验证**：沙箱只有 stable 1.93，缺 `riscv64-vivo-blueos` 定制 target 与 GN |

**因此本线的第一次真实构建请在有定制工具链的环境里执行**，并按 `cargo`/`ninja` 输出修正可能遗漏的引用。已知最可能出问题的地方：

1. `kernel/driver/src/*/mod.rs` 中被删模块的**下游使用方**（若某个通用代码引用了 `gd32_*` 类型）；
2. `kernel/kernel/src/devices/mod.rs` 中按 `target_board` 分支注册的设备；
3. `kernel/hal` 中若有实现方按 SoC 提供 trait 实现，需要确认只剩 rv64 那份。

## 6. 后续路线（建议顺序）

| 阶段 | 目标 | 参照 |
| --- | --- | --- |
| R0 | 在定制工具链下跑通 `qemu_riscv64` 的 `check_all`，修完拆分引入的编译错误 | 本文档第 5 节 |
| R1 | 清理第 3 节列出的遗留项（先 `config.rs`，再 `net/types.rs`） | — |
| R2 | **M → S 态迁移**：M 态薄固件 + S 态内核 + SBI 客户端（`set_timer`/`send_ipi`） | 上游 `book/` 与 RISC-V 特权规范 |
| R3 | **Sv39 分页 + 每进程地址空间 + 按需分页 + COW** | Linux `arch/riscv/mm` |
| R4 | U 态进程（`fork`/`execve`/`waitpid`）+ uaccess | POSIX.1-2024 |
| R5 | 向量扩展上下文（若目标芯片需要） | RVA23 / RVB23 |

## 7. 与上游同步

```bash
git remote add upstream https://github.com/vivoblueos/kernel.git
git fetch upstream
git merge upstream/main        # 只改 arch/riscv* 与板级层时冲突极少
```

本线的改动集中在**已删除的路径**与 `arch/riscv/mod.rs`、构建脚本，上游对 `scheduler/`、`sync/`、`net/` 的修复可以自动合入。
