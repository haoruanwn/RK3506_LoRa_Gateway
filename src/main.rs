use anyhow::Result;

// 1. 声明项目包含的模块
// 这会告诉编译器去寻找同名的.rs文件。
mod alerts;
mod config;
mod lora;
mod models;
mod network;

#[tokio::main]
async fn main() -> Result<()> {
    // 2. 创建一个可以在异步任务间共享数据的通道
    // C++ 中类似的概念是线程安全的队列 (e.g., a locked std::queue)
    let (tx, rx) = tokio::sync::mpsc::channel(100);

    // 3. 启动 LoRa 任务 (生产者)
    // tokio::spawn 类似于 C++ 的 std::thread::detach() 或 std::async
    // 它会创建一个在后台运行的任务
    tokio::spawn(async move {
        if let Err(e) = lora::read_from_lora(tx).await {
            eprintln!("[LoRa任务] 发生严重错误，任务退出: {}", e);
        }
    });

    // 4. 在主任务中运行网络循环 (消费者)
    network::connection_loop(rx).await;

    Ok(())
}