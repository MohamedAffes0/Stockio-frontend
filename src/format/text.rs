//! Counts, order numbers and initials.

fn counted(count: u64, word: &str) -> String {
    let plural = if count > 1 { "s" } else { "" };
    format!("{count} {word}{plural}")
}

/// `1 produit`, `755 produits`.
pub fn products(count: u64) -> String {
    counted(count, "produit")
}

/// `1 commande`, `4 commandes`.
pub fn orders(count: u64) -> String {
    counted(count, "commande")
}

/// `1 article`, `3 articles`.
pub fn articles(count: u64) -> String {
    counted(count, "article")
}

/// `90698` becomes `"90 698"`.
pub fn order_number(id: i64) -> String {
    let digits = id.to_string();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push(' ');
        }
        text.push(digit);
    }
    text
}

/// `"Amira Mansouri"` becomes `"AM"`: first and last words.
pub fn initials(name: &str) -> String {
    let mut words = name.split_whitespace();
    let first = words.next();
    first
        .into_iter()
        .chain(words.next_back())
        .filter_map(|word| word.chars().next())
        .flat_map(char::to_uppercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_products() {
        assert_eq!(products(1), "1 produit");
        assert_eq!(products(755), "755 produits");
    }

    #[test]
    fn takes_the_initials_of_the_first_and_last_names() {
        assert_eq!(initials("Amira Mansouri"), "AM");
        assert_eq!(initials("amel ben ali"), "AA");
        assert_eq!(initials("Élyès"), "É");
        assert_eq!(initials("  "), "");
    }

    #[test]
    fn separates_the_thousands_of_order_numbers() {
        assert_eq!(order_number(7), "7");
        assert_eq!(order_number(90698), "90 698");
        assert_eq!(order_number(1234567), "1 234 567");
    }
}
