//! The currencies a document can use. They are fixed, so they live in code
//! rather than a table; add one here and it is supported everywhere.

/// One supported currency (`Currency` in the API contract).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Currency {
    /// ISO 4217 code.
    pub code: &'static str,
    pub name: &'static str,
    /// Decimals amounts in this currency are written with.
    pub decimals: u8,
}

pub const SUPPORTED: &[Currency] = &[
    Currency {
        code: "IDR",
        name: "Indonesian Rupiah",
        decimals: 2,
    },
    Currency {
        code: "USD",
        name: "US Dollar",
        decimals: 2,
    },
    Currency {
        code: "EUR",
        name: "Euro",
        decimals: 2,
    },
    Currency {
        code: "SGD",
        name: "Singapore Dollar",
        decimals: 2,
    },
    Currency {
        code: "MYR",
        name: "Malaysian Ringgit",
        decimals: 2,
    },
    Currency {
        code: "AUD",
        name: "Australian Dollar",
        decimals: 2,
    },
    Currency {
        code: "JPY",
        name: "Japanese Yen",
        decimals: 0,
    },
];
