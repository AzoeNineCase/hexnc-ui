// SPDX-License-Identifier: MIT
slint::include_modules!();

fn usage() {
    println!("hexnc-ui-preview {}", env!("CARGO_PKG_VERSION"));
    println!("Usage: hexnc-ui-preview [--width PX --height PX]");
    println!("  --width, --height  Logical window size for a responsive preview");
    println!("  --help              Show this message");
    println!("  --version           Show the preview version");
}

fn main() {
    let mut width = None;
    let mut height = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                usage();
                return;
            }
            "--version" => {
                println!("hexnc-ui-preview {}", env!("CARGO_PKG_VERSION"));
                return;
            }
            "--width" | "--height" => {
                let value = args.next().and_then(|value| value.parse::<f32>().ok());
                let Some(value) = value.filter(|value| *value >= 340.0) else {
                    eprintln!("{arg} needs a number of at least 340 logical pixels");
                    std::process::exit(2);
                };
                if arg == "--width" {
                    width = Some(value);
                } else {
                    height = Some(value);
                }
            }
            other => {
                eprintln!("unknown option: {other}");
                usage();
                std::process::exit(2);
            }
        }
    }

    let window = HexPreviewWindow::new().expect("create preview window");
    if let (Some(width), Some(height)) = (width, height) {
        window
            .window()
            .set_size(slint::LogicalSize::new(width, height));
    }
    window.run().expect("run preview window");
}
