//! Amounts of the order the cart would make, computed as the backend does:
//! promotions first, then the shipping on what remains.

use crate::{
    data::{cart::Cart, models::Shipping},
    format,
};

/// In millimes.
#[derive(Debug, PartialEq)]
pub struct Totals {
    /// Items before any discount.
    pub articles: i64,
    pub promotions: i64,
    /// Items after every discount.
    pub net: i64,
    /// `None` until the shipping terms are known.
    pub shipping: Option<i64>,
    /// Still to buy for free shipping; 0 once reached.
    pub to_free_shipping: Option<i64>,
    pub total: Option<i64>,
}

pub fn totals(cart: &Cart, shipping: Option<&Shipping>) -> Option<Totals> {
    let net = format::thousandths(&cart.total)?;
    let terms = shipping.and_then(|terms| {
        Some((
            format::thousandths(&terms.fee)?,
            format::thousandths(&terms.free_threshold)?,
        ))
    });
    let fee = terms.map(|(fee, threshold)| if net >= threshold { 0 } else { fee });

    Some(Totals {
        articles: format::thousandths(&cart.subtotal)?,
        promotions: format::thousandths(&cart.discount_total)?,
        net,
        shipping: fee,
        to_free_shipping: terms.map(|(_, threshold)| (threshold - net).max(0)),
        total: fee.map(|fee| net + fee),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cart(subtotal: &str, discount: &str, total: &str) -> Cart {
        Cart {
            items: Vec::new(),
            subtotal: subtotal.into(),
            discount_total: discount.into(),
            total: total.into(),
        }
    }

    fn terms() -> Shipping {
        Shipping {
            fee: "7.000".into(),
            free_threshold: "150.000".into(),
        }
    }

    #[test]
    fn adds_the_shipping_below_the_threshold() {
        let result = totals(&cart("52.900", "0.800", "52.100"), Some(&terms())).unwrap();
        assert_eq!(result.shipping, Some(7_000));
        assert_eq!(result.total, Some(59_100));
        assert_eq!(result.to_free_shipping, Some(97_900));
    }

    #[test]
    fn offers_the_shipping_from_the_threshold() {
        let amounts = cart("204.955", "20.496", "184.459");
        let result = totals(&amounts, Some(&terms())).unwrap();
        assert_eq!(result.total, Some(184_459));
        assert_eq!(result.to_free_shipping, Some(0));
    }
}
