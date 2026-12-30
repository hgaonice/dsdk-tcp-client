//! CLI 参数定义与路由（`dsdk cli list|build|send`）

mod handlers;
pub mod withhold;

use clap::{Parser, Subcommand};
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "dsdk cli", about = "银行 TCP (DsDk 12-24) 报文命令行调试工具")]
pub struct CliArgs {
    #[command(subcommand)]
    pub command: CliCommand,
}

#[derive(Subcommand)]
pub enum CliCommand {
    /// 列出所有支持的银行码（002-010，含兴业 006）与 12-24 业务入参字段
    List {
        #[arg(long)]
        json: bool,
    },
    /// 仅组包与校验（不发送 TCP）
    Build {
        #[arg(long, default_value = "009")]
        bank: String,
        #[arg(long)]
        bus: String,
        #[arg(short = 'p', long = "param", value_name = "KEY=VAL")]
        params: Vec<String>,
        #[arg(long)]
        lsh: Option<String>,
        #[arg(long)]
        date: Option<String>,
        #[arg(long, default_value = "XJ")]
        account_type: String,
        #[arg(long, default_value = "pipe")]
        sep: String,
        #[arg(long)]
        json: bool,
    },
    /// 组包校验并发送裸 TCP 请求，结构化打印入参、出参与结果码
    Send {
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(long, default_value_t = 18808)]
        port: u16,
        #[arg(long, default_value_t = 30)]
        timeout: u64,
        #[arg(long, default_value = "009")]
        bank: String,
        #[arg(long)]
        bus: String,
        #[arg(short = 'p', long = "param", value_name = "KEY=VAL")]
        params: Vec<String>,
        #[arg(long)]
        lsh: Option<String>,
        #[arg(long)]
        date: Option<String>,
        #[arg(long, default_value = "XJ")]
        account_type: String,
        #[arg(long, default_value = "pipe")]
        sep: String,
        #[arg(long)]
        confirm_write: bool,
        #[arg(long)]
        json: bool,
    },
    /// 批量代扣送盘解析与回盘文件生成（7 家银行）
    Withhold {
        #[command(subcommand)]
        action: withhold::WithholdCommand,
    },
}

pub fn run(raw_args: &[String]) -> ExitCode {
    let mut argv = vec!["dsdk cli".to_string()];
    argv.extend_from_slice(raw_args);
    let parsed = match CliArgs::try_parse_from(argv) {
        Ok(c) => c,
        Err(e) => {
            let _ = e.print();
            return if e.use_stderr() {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            };
        }
    };
    match handlers::execute(parsed.command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("错误: {}", err);
            ExitCode::FAILURE
        }
    }
}
