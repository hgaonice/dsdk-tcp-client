//! 银行 TCP (DsDk 12-24) 三端合一入口：
//! - `dsdk`            → 启动 PC 图形窗口（隐藏黑框终端）
//! - `dsdk cli ...`    → 复用父终端输出执行命令行工具（list / build / send）
//! - `dsdk mcp`        → 通过标准 stdio 管道提供 JSON-RPC 2.0 MCP Server

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cli;
mod gui;
mod mcp;

use std::process::ExitCode;

/// Windows GUI 子系统下，当 CLI 在终端直接运行且标准输出未重定向时，挂载到父终端输出
#[cfg(windows)]
fn attach_parent_console_if_needed() {
    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    const STD_OUTPUT_HANDLE: u32 = (-11i32) as u32;
    unsafe extern "system" {
        fn GetStdHandle(n_std_handle: u32) -> isize;
        fn AttachConsole(dw_process_id: u32) -> i32;
    }
    unsafe {
        let out = GetStdHandle(STD_OUTPUT_HANDLE);
        if out == 0 || out == -1 {
            AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
}

#[cfg(not(windows))]
fn attach_parent_console_if_needed() {}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() <= 1 {
        return match gui::run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                attach_parent_console_if_needed();
                eprintln!("GUI 启动失败: {}", err);
                ExitCode::FAILURE
            }
        };
    }

    match args[1].as_str() {
        "cli" => {
            attach_parent_console_if_needed();
            cli::run(&args[2..])
        }
        "mcp" => {
            mcp::run();
            ExitCode::SUCCESS
        }
        "-h" | "--help" | "help" => {
            attach_parent_console_if_needed();
            println!("dsdk — 银行 TCP (DsDk 12-24) 三端合一调试工具\n");
            println!("用法:");
            println!("  dsdk            直接启动 PC 图形客户端（无黑框终端）");
            println!("  dsdk cli ...    命令行模式（运行 `dsdk cli --help` 查看子命令）");
            println!("  dsdk mcp        启动 stdio MCP Server（供 AI Agent 调用）");
            ExitCode::SUCCESS
        }
        other => {
            attach_parent_console_if_needed();
            eprintln!("未知模式: {}（支持无参启动 GUI、`dsdk cli ...` 或 `dsdk mcp`）", other);
            ExitCode::FAILURE
        }
    }
}
