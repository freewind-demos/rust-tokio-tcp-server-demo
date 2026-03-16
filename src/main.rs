use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use std::sync::Arc;
use tokio::sync::broadcast;

// ========== 消息广播系统 ==========

struct ChatServer {
    sender: broadcast::Sender<String>,
}

impl ChatServer {
    fn new() -> Self {
        let (sender, _) = broadcast::channel(100);
        Self { sender }
    }

    async fn handle_connection(&self, stream: TcpStream, addr: std::net::SocketAddr) {
        let (reader, mut writer) = stream.into_split();
        let mut reader = BufReader::new(reader);

        let mut rx = self.sender.subscribe();

        // 读取用户名
        writer.write_all(b"Enter your username: ").await.unwrap();
        let mut username = String::new();
        reader.read_line(&mut username).await.unwrap();
        let username = username.trim().to_string();

        println!("{} joined from {}", username, addr);

        // 发送欢迎消息
        writer.write_all(format!(
            "Welcome {}! You are in the chat room.\nCommands:\n  - quit: Exit chat\n",
            username
        ).as_bytes()).await.unwrap();

        let username_clone = username.clone();
        let sender_clone = self.sender.clone();

        // 处理用户输入（读和写在同一个任务中）
        tokio::spawn(async move {
            let mut line = String::new();
            let mut reader = reader;
            let mut writer = writer;

            loop {
                tokio::select! {
                    result = reader.read_line(&mut line) => {
                        if result.unwrap_or(0) == 0 {
                            break;
                        }
                        let msg = line.trim();
                        if msg.is_empty() {
                            line.clear();
                            continue;
                        }

                        if msg == "quit" {
                            writer.write_all(b"Goodbye!\n").await.unwrap();
                            break;
                        }

                        // 广播消息
                        let broadcast_msg = format!("[{}]: {}\n", username_clone, msg);
                        let _ = sender_clone.send(broadcast_msg);

                        line.clear();
                    }
                    result = rx.recv() => {
                        match result {
                            Ok(msg) => {
                                if writer.write_all(msg.as_bytes()).await.is_err() {
                                    break;
                                }
                            }
                            Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                            Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                        }
                    }
                }
            }
            println!("{} left", username_clone);
        });
    }
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    println!("=== Rust Tokio TCP 服务器演示 ===\n");

    // 启动聊天服务器
    let chat_server = Arc::new(ChatServer::new());
    let chat_addr = "127.0.0.1:8080";

    let listener = TcpListener::bind(chat_addr).await?;
    println!("聊天服务器监听在 {}", chat_addr);
    println!("使用 telnet 或 nc 连接: telnet {} 8080\n", chat_addr);

    // 接受连接
    loop {
        match listener.accept().await {
            Ok((stream, addr)) => {
                let server = chat_server.clone();
                tokio::spawn(async move {
                    server.handle_connection(stream, addr).await;
                });
            }
            Err(e) => {
                eprintln!("接受连接失败: {}", e);
            }
        }
    }
}
