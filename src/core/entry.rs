fn desktop_entry_lines(content: &str) -> impl Iterator<Item = &str> {
    content
        .lines()
        .skip_while(|line| *line != "[Desktop Entry]")
        .skip(1)
        .take_while(|line| !line.starts_with('['))
}

pub(crate) fn get_desktop_name(content: &str) -> Option<&str> {
    desktop_entry_lines(content).find_map(|line| line.strip_prefix("Name="))
}

pub(super) fn has_desktop_entry_group(content: &str) -> bool {
    content.lines().any(|line| line == "[Desktop Entry]")
}

pub(crate) fn is_hidden(content: &str) -> bool {
    desktop_entry_lines(content).any(|line| line == "NoDisplay=true")
}

fn is_section_header(line: &str) -> bool {
    line.starts_with('[') && line.ends_with(']')
}

fn is_no_display(line: &str) -> bool {
    line.strip_prefix("NoDisplay=").is_some()
}

fn set_no_display_line(line: &str) -> &str {
    if is_no_display(line) {
        "NoDisplay=true"
    } else {
        line
    }
}

pub(super) fn set_no_display(content: &str) -> String {
    let mut result = String::new();
    let mut in_desktop_entry = false;
    let mut has_no_display = false;

    let newline = if content.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };

    for line in content.split_inclusive('\n') {
        let trimmed = line.trim_end();

        if is_section_header(trimmed) {
            if in_desktop_entry && !has_no_display {
                result.push_str("NoDisplay=true");
                result.push_str(newline);
            }

            in_desktop_entry = trimmed == "[Desktop Entry]";
            has_no_display = false;
        }

        if in_desktop_entry && is_no_display(trimmed) {
            result.push_str(&set_no_display_line(trimmed));

            if line.ends_with("\r\n") {
                result.push_str("\r\n");
            } else if line.ends_with('\n') {
                result.push('\n');
            }

            has_no_display = true;
            continue;
        }

        result.push_str(line);
    }

    if in_desktop_entry && !has_no_display {
        if !result.ends_with('\n') {
            result.push_str(newline);
        }

        result.push_str("NoDisplay=true");

        if content.ends_with('\n') {
            result.push_str(newline);
        }
    }

    result
}
