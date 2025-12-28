#[tokio::main]
async fn main() {
    println!(
        "Current dir: {}",
        std::env::current_dir().unwrap().display()
    );
    architecture_app::run_app().await;
}
