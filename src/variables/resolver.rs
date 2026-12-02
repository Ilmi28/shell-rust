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

pub fn resolve_variables_args(args: &mut [String], var_reg: &VariableRegistry) {
    for arg in args {
        resolve_arg(arg, var_reg);
    }
}

fn resolve_arg(arg: &mut String, var_reg: &VariableRegistry) {
    let mut start_index = None;
    for (i, chr) in arg.chars().enumerate() {
        if chr == '$' && i < arg.len() - 1 {
            start_index = Some(i);
        }
    }
    if let Some(start) = start_index {
        if let Some(value) = var_reg.get(&arg[start + 1..]) {
            arg.replace_range(start.., &value);
        } else {
            arg.replace_range(start.., "");
        }
    }
}
