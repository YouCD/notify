# notify — 悬浮通知弹窗

通过 HTTP API 接收 Markdown 内容，在桌面右上角弹出 **Material Design 3** 风格的通知浮窗。

适用于 CI/CD 通知、脚本执行结果推送、监控告警等场景。

## 预览

```
┌──────────────────────────────────────┐
│ ● 部署通知                      ☀ ✕ │  ← M3 标题栏（可拖拽）
├──────────────────────────────────────┤
│ # CI 构建完成                        │
│                                      │
│ **分支** `main` 构建成功              │
│                                      │
│ ```                                  │
│ ✓ 编译通过                           │
│ ✓ 测试通过                           │
│ ✓ 镜像已推送                         │
│ ```                                  │
│                                      │
│ > 耗时: 3m42s                        │
│                          ⤡           │  ← 缩放把手
└──────────────────────────────────────┘
    ↖ 右下角弹出 · 8s 后自动消失
```

## 功能

| 特性 | 说明 |
|------|------|
| **Markdown 渲染** | zorite-markdown 原生渲染：标题、列表、引用、表格、代码块、任务列表、GitHub alerts |
| **语法高亮** | syntect 引擎，light/dark 双主题，覆盖数百种语言 |
| **Material Design 3** | Light/Dark 双主题，16px 圆角 + 1px 描边 |
| **自动高度** | 根据内容估算窗口高度（120px ~ 700px） |
| **自动消失** | 默认 8 秒关闭（`--timeout=0` 关闭该行为） |
| **主题切换** | 标题栏 ☀/☾ 按钮实时切换 |
| **复制** | 标题栏「复制」按钮复制全文 markdown 源；代码块悬停出现「复制」chip（gpui 静态内容无文本选择层，故不提供拖选） |

## 构建

### 前置依赖

```bash
# Arch Linux
sudo pacman -S rust wayland libxkbcommon libxcb fontconfig vulkan-icd-loader

# Ubuntu / Debian
sudo apt install build-essential pkg-config libfontconfig-dev \
  libwayland-dev libxkbcommon-dev libxcb1-dev libxkbcommon-x11-dev libvulkan1

# Fedora
sudo dnf install gcc pkgconf-pkg-config fontconfig-devel \
  wayland-devel libxkbcommon-devel libxcb-devel libxkbcommon-x11-devel vulkan-loader
```

> 需要 Rust ≥ 1.100（gpui-pre 0.3.16 的要求）。

### 编译

```bash
git clone <repo-url> && cd notify
cargo build --release
cp target/release/notify notify_rust
```

## 用法

```bash
# 默认启动（端口 8080，超时 8s，主题跟随系统）
./notify_rust

# 自定义端口
./notify_rust 8081
./notify_rust --port=8081

# 自动消失时间
./notify_rust --timeout=3        # 3 秒后关闭
./notify_rust --timeout=0        # 不自动关闭

# 主题
./notify_rust --theme=auto       # 跟随系统（默认）
./notify_rust --theme=light      # 强制明亮
./notify_rust --theme=dark       # 强制暗黑

# 短选项
./notify_rust -p=8081 -t=5 --theme=dark

# 帮助
./notify_rust --help
```

## HTTP API

### 请求

```
POST /api/notify
Content-Type: application/json
```

| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| `content` | string | 是 | Markdown 内容 |
| `title` | string | 否 | 窗口标题（默认从第一个标题提取） |

### 响应

```json
{"code": 0, "message": "ok"}
```

| 字段 | 类型 | 说明 |
|------|------|------|
| `code` | int | `0` 成功，`-1` 失败 |
| `message` | string | 错误描述 |

### 示例

```bash
# 纯文本
curl -X POST http://localhost:8080/api/notify \
  -H 'Content-Type: application/json' \
  -d '{"content": "# 部署通知\\n发布成功 ✅"}'

# 带标题
curl -X POST http://localhost:8080/api/notify \
  -H 'Content-Type: application/json' \
  -d '{"title": "CI 通知", "content": "# 构建结果\\n- 单元测试: 通过\\n- 集成测试: 通过"}'

# 发送文件内容
jq -Rs '{content: .}' README.md | \
  curl -X POST -H 'Content-Type: application/json' -d @- http://localhost:8080/api/notify

# 管道输入
echo "# 来自管道的通知" | jq -Rs '{content: .}' | \
  curl -X POST -H 'Content-Type: application/json' -d @- http://localhost:8080/api/notify

# Shell 脚本集成
notify() {
  curl -s -X POST http://localhost:8080/api/notify \
    -H 'Content-Type: application/json' \
    -d "$(printf '{"content": "%s"}' "$(echo "$*" | jq -Rs '.')")"
}
notify "## 任务完成\n耗时: $(date -u +%s -d "5 min ago") 秒"
```

## systemd

### 用户服务（推荐，无需 root）

```bash
# 安装
mkdir -p ~/.config/systemd/user
cp notify.service ~/.config/systemd/user/
systemctl --user daemon-reload

# 修改二进制路径
sed -i 's|%h/.local/bin/notify_rust|/path/to/notify|' \
  ~/.config/systemd/user/notify.service

# 启动 & 自启
systemctl --user start notify
systemctl --user enable notify

# 查看状态
systemctl --user status notify

# 日志
journalctl --user -u notify -f
```

### 系统服务（开机自启，无需登录）

> ⚠️ gpui 应用需要用户 session 的显示服务器环境（Wayland 或 X11）。系统服务默认以 root 运行、无这些变量，**必须**按下面配置：

```bash
sudo tee /etc/systemd/system/notify.service > /dev/null << 'EOF'
[Unit]
Description=notify — 悬浮通知弹窗
After=network.target user@1000.service
Requires=user@1000.service

[Service]
Type=simple
User=ycd
ExecStart=/path/to/notify --port=8080 --timeout=8 --theme=auto
Restart=on-failure
RestartSec=5
Environment=DISPLAY=:0
Environment=DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus

[Install]
WantedBy=multi-user.target
EOF
```

> **关键配置说明：**
> - `User=ycd` — **必须**指定普通用户名，否则以 root 运行无法访问用户 session
> - `After=user@1000.service` + `Requires=user@1000.service` — 等待用户 session 完全就绪，避免显示服务器初始化失败
> - `DISPLAY=:0` — X11 显示变量；Wayland 改 `WAYLAND_DISPLAY=wayland-0`
> - `DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus` — 硬编码 UID（`1000` 替换为你机器的实际值），不能用 `%U`（系统服务中会解析为 0）
>
> 配置完成后：
> ```bash
> sudo systemctl daemon-reload
> sudo systemctl enable --now notify
> journalctl -u notify -f
> ```

## 技术栈

| 层 | 技术 |
|---|---|
| 窗口框架 | gpui 0.3（gpui-pre 家族）— LayerShell overlay 通知窗口、圆角透明背景 |
| 内容渲染 | zorite-markdown 0.10 — 原生 gpui 元素渲染（无 WebView） |
| Markdown 解析 | zorite-markdown 内置（CommonMark + GFM 扩展） |
| 语法高亮 | syntect 5 → `on_highlight` 回调 |
| HTTP 服务 | tiny_http 0.12 |
| 设计语言 | Material Design 3 Light / Dark |
| 进程通信 | mpsc 通道（HTTP 线程 → gpui 主循环） |

## 架构

```
┌──────────────────┐     HTTP      ┌──────────────────────────────┐
│  任意客户端       │ ──────────►   │  HTTP 线程                    │
│  curl / CI / 脚本 │               │  tiny_http → 标题/高度估算    │
└──────────────────┘               └────────────┬─────────────────┘
                                                  │ mpsc::channel
                                    ┌────────────▼─────────────────┐
                                    │  gpui 主循环                  │
                                    │  ┌────────────────────────┐   │
                                    │  │ LayerShell 窗口(overlay) │   │
                                    │  │  ├ 标题栏（主题/关闭）    │   │
                                    │  │  ├ MarkdownView        │   │
                                    │  │  │  (zorite-markdown)  │   │
                                    │  │  └ 自动消失计时器        │   │
                                    │  └────────────────────────┘   │
                                    └──────────────────────────────┘
```

**渲染流程：**

1. HTTP 线程收到请求，Markdown → HTML（含语法高亮）
2. HTML 通过 channel 发给 GTK 主线程
3. 主线程创建隐藏窗口 + WebView，加载 HTML
4. WebView 页面加载完成 → JS 获取 `scrollHeight`
5. 窗口调整到精确高度 → 显示窗口（无白屏）
6. 自动消失计时器开始计时，鼠标悬停暂停

## 常见问题

**Q: 编译报错 `webkit2gtk` 找不到？**

```
sudo pacman -S webkit2gtk-4.1  # Arch
sudo apt install libwebkit2gtk-4.1-dev  # Ubuntu
```

**Q: systemd 服务启动后 GTK 初始化失败？**

确保服务配置了正确的环境变量：

```
Environment=DISPLAY=:0
Environment=DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/<UID>/bus
User=<your-username>
```

**Q: systemd 启动后 GTK 初始化失败（`Failed to initialize GTK`）？**

```
notify[6869]: called `Result::unwrap()` on an `Err` value: BoolError { message: "Failed to initialize GTK" ...
```

这是系统服务缺少用户 session 环境导致的。**必须配置三项**：

```
User=ycd                              # 以普通用户运行
After=user@1000.service                # 等用户 session 就绪
Environment=DBUS_SESSION_BUS_ADDRESS=  # 正确 D-Bus 路径
```

详见上方 [系统服务](#系统服务开机自启无需登录) 章节的完整配置。

**Q: 弹窗不出现？**

- 确认服务在运行：`curl http://localhost:8080/api/notify -d '{}'`
- 查看服务日志：`journalctl --user -u notify -f`（用户服务）或 `journalctl -u notify -f`（系统服务）
- 检查 `DISPLAY` 环境变量是否正确

## 进阶用法

### CI/CD 集成（GitHub Actions）

```yaml
- name: 发送通知
  run: |
    curl -X POST http://your-server:8080/api/notify \
      -H 'Content-Type: application/json' \
      -d "$(cat <<EOF
  {
    "title": "CI ${{ github.workflow }}",
    "content": "# ${{ github.repository }}\\n**分支**: ${{ github.ref_name }}\\n**提交**: ${{ github.sha }}\\n**状态**: ${{ job.status }}"
  }
  EOF
  )"
```

### Watch 模式（配合 inotify）

```bash
while inotifywait -e close_write /var/log/app.log; do
  tail -5 /var/log/app.log | jq -Rs '{content: .}' | \
    curl -X POST -H 'Content-Type: application/json' -d @- http://localhost:8080/api/notify
done
```
