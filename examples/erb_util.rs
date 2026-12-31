use active_support_rs::erb_util::{html_escape, json_escape};

fn main() {
    println!("--- ERB Utilities (Escaping) Examples ---");

    let unsafe_html = "<script>alert('xss');</script> & \"quotes\"";
    let safe_html = html_escape(unsafe_html);
    println!("Unsafe HTML: {}", unsafe_html);
    println!("Escaped HTML: {}", safe_html);

    let json_str = "{\"message\": \"</script><script>alert('xss')</script>\"}";
    let safe_json = json_escape(json_str);
    println!("Unsafe JSON: {}", json_str);
    println!("Escaped JSON: {}", safe_json);
}
