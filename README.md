# remoterun-server

一个用 Rust 编写的简单 HTTP 服务。

## 功能

- 服务启动时必须通过 `--pwd` 指定访问密码
- 只提供一个接口：`POST /run`
- 请求参数包含 `command` 和 `password`
- 密码正确后执行命令，并返回命令执行日志
- 提供 Linux 目标构建脚本
- 提供基于 `nohup` 的启动和停止脚本

## 接口说明

请求：

```json
{
  "command": "echo hello",
  "password": "your-password"
}
```

响应：

```json
{
  "success": true,
  "exit_code": 0,
  "stdout": "hello\n",
  "stderr": "",
  "combined_log": "hello\n"
}
```

## 本地运行

```bash
cargo run -- --pwd your-password
```

默认监听 `0.0.0.0:8080`，也可以指定：

```bash
cargo run -- --pwd your-password --host 0.0.0.0 --port 8080
```

## 构建 Linux 可执行文件

```bash
./scripts/build-linux.sh
```

默认输出文件：

```bash
target/x86_64-unknown-linux-musl/release/remoterun-server
```

## 后台启动

```bash
./scripts/start.sh your-password
```

可选环境变量：

```bash
HOST=0.0.0.0
PORT=8080
BIN_PATH=/your/path/remoterun-server
```

日志文件：

```bash
logs/remoterun-server.log
```

PID 文件：

```bash
run/remoterun-server.pid
```

## 停止服务

```bash
./scripts/stop.sh
```

## 调用示例

```bash
curl -X POST http://127.0.0.1:8080/run \
  -H 'Content-Type: application/json' \
  -d '{"command":"uname -a","password":"your-password"}'
```

返回值示例: 


```log
{"success":true,"exit_code":0,"stdout":"Darwin nocilantrodeAir 25.4.0 Darwin Kernel Version 25.4.0: Thu Mar 19 19:33:43 PDT 2026; root:xnu-12377.101.15~1/RELEASE_ARM64_T8142 arm64\n","stderr":"","combined_log":"Darwin nocilantrodeAir 25.4.0 Darwin Kernel Version 25.4.0: Thu Mar 19 19:33:43 PDT 2026; root:xnu-12377.101.15~1/RELEASE_ARM64_T8142 arm64\n"}
```
