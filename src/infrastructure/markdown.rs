//! Markdown 渲染基础设施。
//!
//! 流水线：comrak 解析渲染 → syntect 代码高亮 → ammonia 清洗（防 XSS）。
//!
//! 渲染结果以 `Html` 形式直接插入页面，因此所有不可信内容都必须经过
//! comrak（转义原始 HTML 之外内容）与 ammonia（白名单标签/属性）双重处理。

use comrak::options::Plugins;
use comrak::plugins::syntect::SyntectAdapter;
use comrak::{markdown_to_html_with_plugins, Options};

/// 代码高亮主题（syntect 内置主题，输出内联样式，无需额外 CSS）。
const CODE_THEME: &str = "base16-ocean.dark";

/// 将 Markdown 渲染为安全的 HTML。
///
/// - 支持 GFM 扩展（comrak 默认开启：表格、删除线、任务列表等）。
/// - 代码块使用 syntect 高亮。
/// - 原始 HTML 允许通过，但统一由 ammonia 清洗。
pub fn render_markdown(markdown: &str) -> String {
    let mut options = Options::default();
    // 放行原始 HTML，随后交给 ammonia 消毒。
    options.render.r#unsafe = true;

    // 开启常用的 GFM 扩展。
    options.extension.strikethrough = true;
    options.extension.table = true;
    options.extension.autolink = true;
    options.extension.tasklist = true;
    options.extension.footnotes = true;
    // 标题生成 id（空 = 无前缀），目录锚点依赖它。
    options.extension.header_id_prefix = Some(String::new());

    let highlighter = SyntectAdapter::new(Some(CODE_THEME));
    let mut plugins = Plugins::default();
    plugins.render.codefence_syntax_highlighter = Some(&highlighter);

    let html = markdown_to_html_with_plugins(markdown, &options, &plugins);
    sanitize(&html)
}

/// 清洗 HTML：白名单标签与属性，剥离脚本、事件处理器等危险内容。
fn sanitize(html: &str) -> String {
    let mut builder = ammonia::Builder::default();
    // syntect 高亮输出内联样式与 class，需要保留。
    builder
        .add_tag_attributes("span", &["style", "class"])
        .add_tag_attributes("pre", &["class"])
        .add_tag_attributes("code", &["style", "class"]);
    // 标题 id 用于目录锚点（comrak header_id_prefix 生成）。
    for tag in ["h1", "h2", "h3", "h4", "h5", "h6"] {
        builder.add_tag_attributes(tag, &["id"]);
    }
    builder.clean(html).to_string()
}
