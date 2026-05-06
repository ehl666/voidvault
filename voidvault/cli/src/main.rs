use clap::{Parser, Subcommand};
use std::io::Read;
use voidvault_core::VaultContainer;

#[derive(Parser)]
#[command(name = "voidvault")]
#[command(about = "条目级可否认加密保险箱")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// 创建新容器
    Create {
        #[arg(short, long)]
        output: String,
        #[arg(short, long, default_value = "100")]
        size: u64,
    },
    /// 添加条目（内容从 stdin 或 -f 文件读取）
    Add {
        #[arg(short, long)]
        vault: String,
        #[arg(short, long)]
        name: String,
        #[arg(short, long)]
        file: Option<String>,
    },
    /// 获取条目内容
    Get {
        #[arg(short, long)]
        vault: String,
        #[arg(short, long)]
        name: String,
        #[arg(long)]
        stealth: bool,
    },
    /// 触发幽灵条目自毁
    Ghost {
        #[arg(short, long)]
        vault: String,
        #[arg(short, long)]
        trigger: String,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Create { output, size } => {
            let password = rpassword::prompt_password("主密码: ")?;
            let _ = VaultContainer::create(std::path::Path::new(&output), &password, size)?;
            println!("✅ 容器已创建: {}", output);
        }
        Commands::Add { vault, name, file } => {
            let password = rpassword::prompt_password("主密码: ")?;
            let mut container = VaultContainer::open(&vault, &password)?;
            let data = if let Some(path) = file {
                std::fs::read(path)?
            } else {
                let mut buf = Vec::new();
                std::io::stdin().read_to_end(&mut buf)?;
                buf
            };
            container.add_entry(&name, &data)?;
            println!("✅ 已添加条目: {}", name);
        }
        Commands::Get { vault, name, stealth } => {
            let password = rpassword::prompt_password("主密码: ")?;
            let container = VaultContainer::open(&vault, &password)?;
            match container.get_entry(&name) {
                Some(data) => {
                    data.expose(|b| {
                        std::io::stdout().write_all(b).unwrap();
                    });
                }
                None if !stealth => {
                    eprintln!("❌ 未找到条目");
                    std::process::exit(1);
                }
                None => {}
            }
        }
        Commands::Ghost { vault, trigger } => {
            let password = rpassword::prompt_password("主密码: ")?;
            let mut container = VaultContainer::open(&vault, &password)?;
            container.ghost_trigger(&trigger)?;
            println!("✅ 操作完成");
        }
    }
    Ok(())
}