//! The users as an admin lists them, and the form that adds or edits one.

use leptos_router::location::Url;
use serde::{Deserialize, Serialize};

pub const PAGE_SIZE: i64 = 25;

#[derive(Clone, Deserialize)]
pub struct UserRow {
    pub id: i64,
    pub email: String,
    pub full_name: String,
    pub phone: Option<String>,
    pub role: String,
    pub is_active: bool,
    pub company_name: Option<String>,
    pub vehicle_type: Option<String>,
    pub zone: Option<String>,
}

impl UserRow {
    /// Up to two initials from the full name.
    pub fn initials(&self) -> String {
        let words: Vec<&str> = self.full_name.split_whitespace().collect();
        let first = words.first().and_then(|w| w.chars().next());
        let last = words.last().and_then(|w| w.chars().next());
        match (first, last) {
            (Some(f), Some(l)) if words.len() > 1 => {
                let mut s = String::with_capacity(2);
                s.extend(f.to_uppercase());
                s.extend(l.to_uppercase());
                s
            }
            (Some(f), _) => f.to_uppercase().collect(),
            _ => "?".to_owned(),
        }
    }

    /// "Téléphone ou société" column value.
    pub fn contact(&self) -> String {
        if self.role == "carrier" {
            let mut parts: Vec<&str> = Vec::new();
            if let Some(c) = self.company_name.as_deref() {
                parts.push(c);
            }
            if let Some(v) = self.vehicle_type.as_deref() {
                parts.push(vehicle_label(v));
            }
            if let Some(z) = self.zone.as_deref() {
                parts.push(z);
            }
            if parts.is_empty() {
                "—".to_owned()
            } else {
                parts.join(" · ")
            }
        } else {
            self.phone.clone().unwrap_or_else(|| "—".to_owned())
        }
    }

    /// CSS color index (0–7) based on the user id.
    pub fn color_index(&self) -> u8 {
        (self.id.unsigned_abs() % 8) as u8
    }
}

fn vehicle_label(slug: &str) -> &str {
    match slug {
        "moto" => "Moto",
        "voiture" => "Voiture",
        "camionnette" => "Camionnette",
        "camion" => "Camion",
        other => other,
    }
}

#[derive(Clone, Deserialize)]
pub struct UserList {
    pub items: Vec<UserRow>,
    pub total: i64,
}

/// Per-role counts (always global, not filtered).
#[derive(Clone, Deserialize)]
pub struct UserCounts {
    pub all: i64,
    pub clients: i64,
    pub carriers: i64,
    pub admins: i64,
}

impl UserCounts {
    /// "8 000 clients · 40 livreurs · 3 administrateurs"
    pub fn summary(&self) -> String {
        let mut parts = Vec::new();
        if self.clients > 0 {
            parts.push(format!(
                "{} client{}",
                self.clients,
                if self.clients > 1 { "s" } else { "" }
            ));
        }
        if self.carriers > 0 {
            parts.push(format!(
                "{} livreur{}",
                self.carriers,
                if self.carriers > 1 { "s" } else { "" }
            ));
        }
        if self.admins > 0 {
            parts.push(format!(
                "{} administrateur{}",
                self.admins,
                if self.admins > 1 { "s" } else { "" }
            ));
        }
        parts.join(" · ")
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum UserRole {
    Client,
    Carrier,
    Admin,
}

impl UserRole {
    pub const ALL: [Self; 3] = [Self::Client, Self::Carrier, Self::Admin];

    pub fn slug(self) -> &'static str {
        match self {
            Self::Client => "client",
            Self::Carrier => "carrier",
            Self::Admin => "admin",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.slug() == slug)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Client => "Clients",
            Self::Carrier => "Livreurs",
            Self::Admin => "Admins",
        }
    }

    pub fn count(self, counts: &UserCounts) -> i64 {
        match self {
            Self::Client => counts.clients,
            Self::Carrier => counts.carriers,
            Self::Admin => counts.admins,
        }
    }

    /// CSS modifier class for the role badge.
    pub fn badge_class(self) -> &'static str {
        match self {
            Self::Client => "user-role-client",
            Self::Carrier => "user-role-carrier",
            Self::Admin => "user-role-admin",
        }
    }

    /// Display label (singular) for the role badge.
    pub fn badge_label(self) -> &'static str {
        match self {
            Self::Client => "Client",
            Self::Carrier => "Livreur",
            Self::Admin => "Admin",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "client" => Some(Self::Client),
            "carrier" => Some(Self::Carrier),
            "admin" => Some(Self::Admin),
            _ => None,
        }
    }
}

// --- Form types ---

/// The profile returned by `GET /users/{id}`.
#[derive(Clone, Deserialize)]
pub struct UserDetail {
    pub id: i64,
    pub email: String,
    pub full_name: String,
    pub phone: Option<String>,
    pub role: String,
    pub is_active: bool,
}

/// Carrier-specific fields sent with `POST /users`.
#[derive(Serialize)]
pub struct CarrierInput {
    pub company_name: String,
    pub vehicle_type: String,
    pub zone: Option<String>,
}

/// Body of `POST /users`.
#[derive(Serialize)]
pub struct CreateUser {
    pub email: String,
    pub password: String,
    pub role: String,
    pub full_name: String,
    pub phone: Option<String>,
    pub carrier: Option<CarrierInput>,
}

/// Body of `PUT /users/{id}` (role cannot be changed).
#[derive(Serialize)]
pub struct UpdateUser {
    pub email: String,
    pub full_name: String,
    pub phone: Option<String>,
}

#[derive(Clone, Default, PartialEq)]
pub struct UserFilter {
    pub role: Option<UserRole>,
    pub q: String,
    pub page: i64,
}

impl UserFilter {
    /// Query string for `GET /users`.
    pub fn query(&self) -> String {
        let mut parts = Vec::new();
        if let Some(role) = self.role {
            parts.push(format!("role={}", role.slug()));
        }
        let q = self.q.trim();
        if !q.is_empty() {
            parts.push(format!("q={}", Url::escape(q)));
        }
        parts.push(format!("limit={PAGE_SIZE}"));
        parts.push(format!("offset={}", self.page * PAGE_SIZE));
        parts.join("&")
    }
}
