//! Amounts of the order the cart would make, computed as the backend does:
//! promotions first, then the coupon, then the shipping on what remains.

use crate::{
    data::{
        models::{Coupon, Shipping},
        shop::cart::Cart,
    },
    format,
};

/// In millimes.
#[derive(Clone, Debug, PartialEq)]
pub struct Totals {
    /// Items before any discount.
    pub articles: i64,
    pub promotions: i64,
    /// `None` without a coupon, or below its minimum.
    pub coupon: Option<i64>,
    /// What the minimum of the coupon still misses.
    pub coupon_missing: Option<i64>,
    /// Items after every discount.
    pub net: i64,
    /// `None` until the shipping terms are known.
    pub shipping: Option<i64>,
    /// Still to buy for free shipping; 0 once reached.
    pub to_free_shipping: Option<i64>,
    pub total: Option<i64>,
}

pub fn totals(cart: &Cart, coupon: Option<&Coupon>, shipping: Option<&Shipping>) -> Option<Totals> {
    let after_promotions = format::thousandths(&cart.total)?;
    let (mut discount, mut missing) = (None, None);
    if let Some(coupon) = coupon {
        let minimum = format::thousandths(&coupon.min_order_amount)?;
        if after_promotions < minimum {
            missing = Some(minimum - after_promotions);
        } else {
            discount = Some(format::percent_of(
                after_promotions,
                &coupon.discount_percent,
            )?);
        }
    }
    let net = after_promotions - discount.unwrap_or(0);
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
        coupon: discount,
        coupon_missing: missing,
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

    fn coupon(percent: &str, minimum: &str) -> Coupon {
        Coupon {
            code: "TEST".into(),
            discount_percent: percent.into(),
            min_order_amount: minimum.into(),
            ends_at: String::new(),
            client_id: None,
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
        let result = totals(&cart("52.900", "0.800", "52.100"), None, Some(&terms())).unwrap();
        assert_eq!(result.shipping, Some(7_000));
        assert_eq!(result.total, Some(59_100));
        assert_eq!(result.to_free_shipping, Some(97_900));
    }

    #[test]
    fn applies_the_coupon_after_the_promotions() {
        // Same figures as the test of the backend.
        let amounts = cart("204.955", "20.496", "184.459");
        let result = totals(&amounts, Some(&coupon("10", "0")), Some(&terms())).unwrap();
        assert_eq!(result.coupon, Some(18_446));
        assert_eq!(result.total, Some(166_013));
        assert_eq!(result.to_free_shipping, Some(0));
    }

    #[test]
    fn refuses_a_coupon_below_its_minimum() {
        let amounts = cart("52.900", "0.800", "52.100");
        let result = totals(&amounts, Some(&coupon("10", "100")), None).unwrap();
        assert_eq!(result.coupon, None);
        assert_eq!(result.coupon_missing, Some(47_900));
        assert_eq!(result.total, None);
    }
}
