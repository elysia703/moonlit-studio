use super::Files;

// Retain code at line boundaries, skipping nested comments and Swift string literals.
fn imports_ui(source: &str) -> bool {
    let mut chars = source.chars().peekable();
    let mut code = String::new();
    let mut depth = 0;
    let mut string = false;
    while let Some(c) = chars.next() {
        if string {
            if c == '\\' {
                chars.next();
            } else if c == '"' {
                string = false;
            }
        } else if c == '/' && chars.peek() == Some(&'*') {
            chars.next();
            depth += 1;
            code.push(' ');
        } else if depth > 0 {
            if c == '*' && chars.peek() == Some(&'/') {
                chars.next();
                depth -= 1;
            }
        } else if c == '/' && chars.peek() == Some(&'/') {
            chars.by_ref().take_while(|&x| x != '\n').for_each(drop);
            code.push('\n');
        } else if c == '"' {
            string = true;
            code.push(' ');
        } else {
            code.push(c);
        }
    }
    code.split(['\n', ';']).any(|line| {
        let mut tokens = line.split_whitespace().skip_while(|s| {
            s.starts_with('@')
                || matches!(
                    *s,
                    "public" | "private" | "internal" | "package" | "fileprivate"
                )
        });
        if tokens.next() != Some("import") {
            return false;
        }
        let mut module = tokens.next();
        if matches!(
            module,
            Some("struct" | "class" | "func" | "enum" | "protocol" | "typealias" | "var" | "let")
        ) {
            module = tokens.next();
        }
        module.and_then(|s| s.split('.').next()) == Some("SwiftUI")
    })
}

pub(super) fn detect(files: &Files) -> Option<String> {
    if files
        .iter()
        .any(|(path, text)| path.ends_with(".swift") && imports_ui(text))
    {
        return Some("SwiftUI".into());
    }
    files
        .get("Package.swift")
        .filter(|s| {
            s.lines()
                .any(|l| !l.trim_start().starts_with("//") && l.contains("github.com/vapor/vapor"))
        })
        .map(|_| "Vapor".into())
}
