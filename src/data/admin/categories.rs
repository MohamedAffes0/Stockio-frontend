//! The categories page: what it counts, and the icon file to send.

use crate::{data::models::Category, format};

/// The backend refuses a larger file.
pub const MAX_ICON_BYTES: f64 = 64.0 * 1024.0;

/// `12 catégories · 755 produits`.
pub fn summary(categories: &[Category]) -> String {
    let products = categories
        .iter()
        .map(|category| category.product_count.unwrap_or(0))
        .sum();
    let count = categories.len();
    let plural = if count > 1 { "s" } else { "" };
    format!("{count} catégorie{plural} · {}", format::products(products))
}

/// Whether the backend would refuse to delete it: products refer to it.
pub fn in_use(category: &Category) -> bool {
    category.product_count.unwrap_or(0) > 0
}

/// Why the file cannot be sent, if it cannot.
pub fn icon_problem(name: &str, bytes: f64) -> Option<&'static str> {
    if !name.to_lowercase().ends_with(".svg") {
        Some("L'icône doit être un fichier SVG.")
    } else if bytes > MAX_ICON_BYTES {
        Some("L'icône dépasse 64 Ko.")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn category(count: Option<u64>) -> Category {
        Category {
            id: 1,
            name: "Frais".to_owned(),
            icon: None,
            product_count: count,
        }
    }

    #[test]
    fn counts_the_categories_and_their_products() {
        let list = [category(Some(100)), category(Some(28))];
        assert_eq!(summary(&list), "2 catégories · 128 produits");
        assert_eq!(summary(&[category(Some(1))]), "1 catégorie · 1 produit");
        assert_eq!(summary(&[]), "0 catégorie · 0 produit");
    }

    #[test]
    fn a_category_with_products_is_in_use() {
        assert!(in_use(&category(Some(1))));
        assert!(!in_use(&category(Some(0))));
        assert!(!in_use(&category(None)));
    }

    #[test]
    fn refuses_a_file_that_is_not_a_small_svg() {
        assert_eq!(icon_problem("a.SVG", 100.0), None);
        assert!(icon_problem("a.png", 100.0).is_some());
        assert!(icon_problem("a.svg", MAX_ICON_BYTES + 1.0).is_some());
    }
}
