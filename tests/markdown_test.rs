//! Markdown 渲染测试。

use dioxus_blog::infrastructure::markdown::render_markdown;

#[test]
fn renders_headings_lists_quotes_links() {
    let html = render_markdown(
        r#"# 标题

- 列表项一
- 列表项二

> 引用文本

[链接](https://example.com)
"#,
    );
    // 标题带 id（目录锚点）与锚点链接（CSS 默认隐藏）。
    assert!(html.contains(r#"<h1 id="标题">标题"#), "{html}");
    assert!(html.contains("href=\"#标题\""), "{html}");
    assert!(html.contains("<li>列表项一</li>"), "{html}");
    assert!(html.contains("<blockquote>"), "{html}");
    assert!(html.contains(r#"href="https://example.com""#), "{html}");
}

#[test]
fn renders_code_fence_with_highlight() {
    let html = render_markdown("```rust\nfn main() {}\n```");
    assert!(html.contains("<pre>"), "{html}");
    assert!(html.contains("<code"), "{html}");
    // syntect 高亮输出内联样式 span。
    assert!(html.contains("style="), "{html}");
}

#[test]
fn strips_script_tags() {
    let html = render_markdown("<script>alert('xss')</script>正文");
    assert!(!html.contains("<script>"), "{html}");
    assert!(html.contains("正文"), "{html}");
}

#[test]
fn strips_event_handler_attributes() {
    let html = render_markdown(r#"<img src="x.png" onerror="alert(1)">"#);
    assert!(!html.contains("onerror"), "{html}");
    assert!(html.contains("src=\"x.png\""), "{html}");
}

#[test]
fn renders_tables_and_bold() {
    let html = render_markdown(
        r#"| 列一 | 列二 |
|---|---|
| a | b |

**加粗**
"#,
    );
    assert!(html.contains("<table>"), "{html}");
    assert!(html.contains("<strong>加粗</strong>"), "{html}");
}

#[test]
fn empty_input_produces_no_crash() {
    let html = render_markdown("");
    assert!(html.is_empty() || html.contains("<"));
}
