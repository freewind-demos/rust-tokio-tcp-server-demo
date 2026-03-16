# Rust Tokio TCP Server Demo

本 Demo 展示如何使用 Rust Tokio 异步框架构建 TCP 服务器，包括多人聊天室功能。

## 核心概念

### 1. Tokio 异步运行时
Tokio 是 Rust 的异步运行时，提供：
- 多线程任务调度
- 异步 I/O 操作
- 定时器和延迟

### 2. TCP 连接处理
- `TcpListener` - 监听 TCP 连接
- `TcpStream` - 处理单个连接
- `into_split()` - 分离读写半通道

### 3. 异步 I/O
- `AsyncBufReadExt` - 异步缓冲读取
- `AsyncWriteExt` - 异步写入

### 4. 广播频道
- `broadcast::channel` - 多消费者消息广播
- `Sender` / `Receiver` - 生产者和消费者

### 5. 并发聊天服务器
- 每个连接独立任务
- 消息广播给所有用户
- 优雅处理连接关闭

## 运行

```bash
cd rust-tokio-tcp-server-demo
cargo run
```

在另一个终端使用 telnet 连接：
```bash
telnet 127.0.0.1 8080
```

## 文件结构

```
rust-tokio-tcp-server-demo/
├── Cargo.toml      # 依赖配置
├── src/
│   └── main.rs     # 主程序
└── README.md       # 本文件
```
