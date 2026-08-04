# ============================================================================
# Dockerfile —— 后端服务镜像构建脚本
#
# 采用多阶段构建（multi-stage build）以减小最终镜像体积：
#   阶段一（builder）：完整 Rust 工具链环境，编译发布版可执行文件
#   阶段二（runtime）：精简的 debian-slim 环境，仅包含运行所需依赖
# ============================================================================

# ---- 阶段一：构建 ----
FROM rust:1.97-bookworm AS builder
WORKDIR /app
# 先拷贝清单文件，利用 Docker 层缓存：依赖不变时无需重新下载 crate
COPY Cargo.toml Cargo.lock ./
# 用一个空 main.rs 先编译一遍，让依赖层进入缓存
RUN mkdir src && echo 'fn main() {}' > src/main.rs \
    && cargo build --release \
    && rm -rf src
# 再拷贝真实源码并增量编译
COPY src ./src
RUN touch src/main.rs && cargo build --release

# ---- 阶段二：运行 ----
FROM debian:bookworm-slim
# 安装 ca-certificates，保证 HTTPS 相关能力可用
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
# 从构建阶段复制编译好的可执行文件
COPY --from=builder /app/target/release/order-management /usr/local/bin/
# 默认运行环境变量：监听地址 + 数据目录
ENV BIND_ADDR=0.0.0.0:21888 \
    DATA_DIR=/data
# 对外暴露端口
EXPOSE 21888
# 数据目录挂载点
VOLUME ["/data"]
# 容器启动命令
ENTRYPOINT ["order-management"]