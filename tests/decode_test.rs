//! 路径段解码测试。

use dioxus_blog::app::decode_path_segment;

#[test]
fn decodes_percent_encoded_segment() {
    // "技术" 的 UTF-8 percent 编码。
    assert_eq!(decode_path_segment("%E6%8A%80%E6%9C%AF"), "技术");
    // 已解码的值保持幂等。
    assert_eq!(decode_path_segment("技术"), "技术");
    assert_eq!(decode_path_segment("rust"), "rust");
    assert_eq!(decode_path_segment("a%20b"), "a b");
    // 无效编码原样返回。
    assert_eq!(decode_path_segment("%ZZ"), "%ZZ");
}
