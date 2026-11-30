//! Values the backend accepts in a client profile, with their labels.

/// Value sent and label shown.
pub type Options = &'static [(&'static str, &'static str)];

pub const SEXES: Options = &[("F", "Femme"), ("M", "Homme")];

pub const OCCUPATIONS: Options = &[
    ("etudiant", "Étudiant"),
    ("employe", "Employé"),
    ("fonctionnaire", "Fonctionnaire"),
    ("independant", "Indépendant"),
    ("ouvrier", "Ouvrier"),
    ("sans_emploi", "Sans emploi"),
    ("retraite", "Retraité"),
    ("autre", "Autre"),
];

pub const EDUCATION_LEVELS: Options = &[
    ("primaire", "Primaire"),
    ("secondaire", "Secondaire"),
    ("baccalaureat", "Baccalauréat"),
    ("licence", "Licence"),
    ("master", "Master"),
    ("doctorat", "Doctorat"),
];

pub const MARITAL_STATUSES: Options = &[
    ("celibataire", "Célibataire"),
    ("marie", "Marié"),
    ("divorce", "Divorcé"),
    ("veuf", "Veuf"),
];

pub const INCOME_BRACKETS: Options =
    &[("faible", "Faible"), ("moyen", "Moyen"), ("eleve", "Élevé")];

pub const GOVERNORATES: [&str; 24] = [
    "Ariana",
    "Béja",
    "Ben Arous",
    "Bizerte",
    "Gabès",
    "Gafsa",
    "Jendouba",
    "Kairouan",
    "Kasserine",
    "Kébili",
    "Le Kef",
    "Mahdia",
    "Manouba",
    "Médenine",
    "Monastir",
    "Nabeul",
    "Sfax",
    "Sidi Bouzid",
    "Siliana",
    "Sousse",
    "Tataouine",
    "Tozeur",
    "Tunis",
    "Zaghouan",
];

/// The backend accepts households of 1 to this many people.
pub const MAX_HOUSEHOLD_SIZE: i16 = 20;
