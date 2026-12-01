pub fn validate_key(key: &str) -> bool {
    for (i, chr) in key.chars().enumerate() {
        if (i == 0 && !chr.is_alphabetic() && chr != '_') || (!chr.is_alphanumeric() && chr != '_')
        {
            return false;
        }
    }
    true
}
