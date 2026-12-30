mod estimate;
mod highlight;
mod server;
mod window;

use std::sync::mpsc;
use std::thread;
use window::Theme;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!("notify — 悬浮通知弹窗（gpui + zorite-markdown）");
        println!();
        println!("用法:");
        println!("  notify [OPTIONS]");
        println!("  notify [PORT] [OPTIONS]");
        println!();
        println!("选项:");
        println!("  -p, --port=<PORT>       HTTP 服务端口（默认 8080）");
        println!("  -t, --timeout=<SEC>     自动关闭秒数，0 为不关闭（默认 8）");
        println!("  --theme=<auto|light|dark>  主题模式（默认 auto，等同 light）");
        println!("  -h, --help              显示此帮助");
        println!();
        println!("示例:");
        println!("  notify");
        println!("  notify 8080");
        println!("  notify --port=8080 --timeout=3 --theme=dark");
        println!("  notify --timeout=0 --theme=light");
        return;
    }

    let port: u16 = args
        .iter()
        .find_map(|a| {
            a.strip_prefix("--port=")
                .or_else(|| a.strip_prefix("-p="))
                .or_else(|| a.strip_prefix("-p").filter(|s| !s.is_empty()))
                .and_then(|s| s.parse().ok())
        })
        .or_else(|| args.get(1).and_then(|s| s.parse().ok()))
        .unwrap_or(8080);

    let timeout_secs: u64 = args
        .iter()
        .find_map(|a| {
            a.strip_prefix("--timeout=")
                .or_else(|| a.strip_prefix("-t="))
                .or_else(|| a.strip_prefix("-t").filter(|s| !s.is_empty()))
                .and_then(|s| s.parse().ok())
        })
        .unwrap_or(8);

    let theme = args
        .iter()
        .find_map(|a| a.strip_prefix("--theme="))
        .map(|s| match s {
            "light" => Theme::Light,
            "dark" => Theme::Dark,
            _ => Theme::Auto,
        })
        .unwrap_or(Theme::Auto);

    let (tx, rx) = mpsc::channel::<window::Notification>();

    thread::spawn(move || {
        server::start(tx, port, theme);
    });

    match timeout_secs {
        0 => println!("notify service started on port {} (no auto-dismiss)", port),
        t => println!("notify service started on port {} (timeout: {}s)", port, t),
    }

    window::run(rx, timeout_secs, theme);
}