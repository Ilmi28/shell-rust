use crate::variables::VariableRegistry;

pub fn validate_key(key: &str) -> bool {
    for (i, chr) in key.chars().enumerate() {
        if (i == 0 && !chr.is_alphabetic() && chr != '_') || (!chr.is_alphanumeric() && chr != '_')
        {
            return false;
        }
    }
    true
}

pub fn resolve_variables_args(args: &mut Vec<String>, var_reg: &VariableRegistry) {
    for arg in args.iter_mut() {
        resolve_arg(arg, var_reg);
    }
    args.retain(|a| !a.is_empty())
}

fn resolve_arg(arg: &mut String, var_reg: &VariableRegistry) {
    let mut out = String::with_capacity(arg.len());
    let mut chars = arg.char_indices().peekable();
    let mut last_copied = 0;
    while let Some((i, chr)) = chars.next() {
        if chr != '$' {
            continue;
        }
        if let Some(&(_, '{')) = chars.peek() {
            chars.next();
            let name_start = i + 2;
            if let Some((end, _)) = chars.find(|&(_, c)| c == '}') {
                out.push_str(&arg[last_copied..i]);
                if let Some(value) = var_reg.get(&arg[name_start..end]) {
                    out.push_str(&value);
                }
                last_copied = end + 1;
            }
        } else if i + 1 < arg.len() {
            out.push_str(&arg[last_copied..i]);
            if let Some(value) = var_reg.get(&arg[i + 1..]) {
                out.push_str(&value);
            }
            last_copied = arg.len();
            break;
        }
    }
    if last_copied > 0 {
        out.push_str(&arg[last_copied..]);
        *arg = out;
    }
}
