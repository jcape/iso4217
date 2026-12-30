//! XML Generation.

mod config;
mod recordset;

use crate::xml::{config::Config, recordset::EntrySet};
use iso4217_parser::{CurrencyDoc, CurrencyEntry};
use proc_macro2::TokenStream;
use quick_xml::de;
use std::{env, fs::File, io::BufReader};
use syn::{Error, Meta, Result, Token, parse::Parser, punctuated::Punctuated};

/// Construct the error enum token.
#[expect(clippy::single_call_fn, reason = "Clean code.")]
fn build_error() -> TokenStream {
    quote::quote! {
        /// Errors encountered when interacting ISO 4217 currency codes.
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        #[non_exhaustive]
        pub enum Error {
            /// The code given is not a correct string or numeric code.
            InvalidCode,
            /// The code string given is the wrong length to be a currency code.
            InvalidLength,
            /// The code given contains characters other than upper-case ASCII letters.
            InvalidCharset,
            /// The country in question does not have a universal currency.
            NoUniversalCurrency,
        }
    }
}

/// Generate the currency code enum.
#[expect(clippy::single_call_fn, reason = "Clean code.")]
fn build_enum(entryset: &EntrySet, zerocopy: Option<String>) -> TokenStream {
    let doc = entryset.doc();
    let id = entryset.ident();
    let num = entryset.number();

    let zc_derive = if let Some(zc) = zerocopy {
        quote::quote! {
            #[cfg_attr(feature = #zc, derive(::zerocopy::TryFromBytes, ::zerocopy::IntoBytes))]
        }
    } else {
        quote::quote! {}
    };

    quote::quote! {
        /// ISO 4217 Currency Codes.
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        #zc_derive
        #[non_exhaustive]
        #[repr(u16)]
        pub enum Currency {
            #(
                #[doc = #doc]
                #id = #num,
            )*
        }
    }
}

/// Build the implementation block for the currency enum.
#[expect(clippy::too_many_lines, clippy::single_call_fn, reason = "Clean code.")]
fn build_impl(entryset: &EntrySet) -> TokenStream {
    let currency = entryset.currency();
    let bytes = entryset.bytes();
    let id = entryset.ident();
    let number = entryset.number();
    let name = entryset.name();
    let is_fund = entryset.is_fund();
    let minor_unit = entryset.minor_unit();
    let country_ident = entryset.country_ident();
    let currency_ident = entryset.currency_ident();

    quote::quote! {
        impl Currency {
            /// Try to derive a currency from the given numeric code.
            #[inline]
            pub const fn from_u16(value: u16) -> Result<Self, Error> {
                match value {
                    #(
                        #number => Ok(Self::#id),
                    )*

                    _ => Err(Error::InvalidCode),
                }
            }

            /// Try to derive a currency from the given byte slice.
            ///
            /// The slice must contain exactly three upper-case ASCII alphabetic
            /// characters.
            ///
            /// # Errors
            ///
            /// - [`Error::InvalidLength`] if the slice is not three bytes long.
            /// - [`Error::InvalidCharset`] if any byte is not an upper-case ASCII
            ///   letter.
            /// - [`Error::InvalidCode`] if the bytes are not a known currency code.
            ///
            /// # Examples
            ///
            /// ```
            /// use iso4217_static::{Currency, Error};
            ///
            /// assert_eq!(Ok(Currency::UsDollar), Currency::from_bytes(b"USD"));
            /// assert_eq!(Err(Error::InvalidLength), Currency::from_bytes(b"USDX"));
            /// assert_eq!(Err(Error::InvalidCharset), Currency::from_bytes(b"usd"));
            /// assert_eq!(Err(Error::InvalidCharset), Currency::from_bytes(b"U5D"));
            /// assert_eq!(Err(Error::InvalidCode), Currency::from_bytes(b"AAA"));
            /// ```
            #[inline]
            pub const fn from_bytes(value: &[u8]) -> Result<Self, Error> {
                let [first, second, third] = value else {
                    return Err(Error::InvalidLength);
                };

                if !first.is_ascii_uppercase()
                    || !second.is_ascii_uppercase()
                    || !third.is_ascii_uppercase()
                {
                    return Err(Error::InvalidCharset);
                }

                match value {
                    #(
                        #bytes => Ok(Self::#id),
                    )*

                    _ => Err(Error::InvalidCode),
                }
            }

            /// Try to derive a currency from the given ASCII string slice.
            ///
            /// # Errors
            ///
            /// See [`Currency::from_bytes()`].
            #[inline]
            pub const fn from_str_slice(value: &str) -> Result<Self, Error> {
                Self::from_bytes(value.as_bytes())
            }

            /// The string code for this currency value.
            #[inline]
            #[must_use]
            pub const fn as_str(&self) -> &'static str {
                match self {
                    #(
                        Self::#id => #currency,
                    )*
                }
            }

            /// The name of this currency.
            #[inline]
            #[must_use]
            pub const fn name(&self) -> &'static str {
                match self {
                    #(
                        Self::#id => #name,
                    )*
                }
            }

            /// Whether this currency code represents a fund or not.
            #[inline]
            #[must_use]
            pub const fn is_fund(&self) -> bool {
                match self {
                    #(
                        Self::#id => #is_fund,
                    )*
                }
            }

            /// The minor unit decimal place, if there is a minor unit.
            #[inline]
            #[must_use]
            pub const fn minor_unit(&self) -> Option<u8> {
                match self {
                    #(
                        Self::#id => #minor_unit,
                    )*
                }
            }

            /// The primary currency for the given country, if there is one.
            #[inline]
            #[must_use]
            pub const fn from_numeric_country(value: iso3166_static::Numeric) -> Option<Self> {
                match value {
                    #(
                        iso3166_static::Numeric::#country_ident => Some(Self::#currency_ident),
                    )*

                    _ => None,
                }
            }

            /// The primary currency for the given country, if there is one.
            #[inline]
            #[must_use]
            pub const fn from_alpha2_country(value: iso3166_static::Alpha2) -> Option<Self> {
                match value {
                    #(
                        iso3166_static::Alpha2::#country_ident => Some(Self::#currency_ident),
                    )*

                    _ => None,
                }
            }

            /// The primary currency for the given country, if there is one.
            #[inline]
            #[must_use]
            pub const fn from_alpha3_country(value: iso3166_static::Alpha3) -> Option<Self> {
                match value {
                    #(
                        iso3166_static::Alpha3::#country_ident => Some(Self::#currency_ident),
                    )*

                    _ => None,
                }
            }
        }
    }
}

/// Actual code generation. Fallible to produce errors.
#[expect(clippy::single_call_fn, reason = "Clean code")]
pub(crate) fn try_generate(input: TokenStream) -> Result<TokenStream> {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").map_err(|error| {
        let message = format!("CARGO_MANIFEST_DIR variable not found: {error}");
        Error::new_spanned(&input, message)
    })?;

    let Config {
        xml,
        span,
        zerocopy,
    } = Punctuated::<Meta, Token![,]>::parse_terminated
        .parse2(input)
        .and_then(|args| Config::build(&manifest_dir, &args))?;

    let file = File::open(&xml).map_err(|error| {
        let message = format!("Could not open `xml` file: {error}");
        Error::new(span, message)
    })?;

    let reader = BufReader::new(file);

    let doc = de::from_reader::<_, CurrencyDoc>(reader).map_err(|error| {
        let message = format!("Could not parse XML file: {error}");
        Error::new(span, message)
    })?;

    let mut entries = doc.table().entries().to_vec();
    entries.sort_by_cached_key(CurrencyEntry::number);

    let entryset = EntrySet::from_entries(&entries);

    let mut retval = build_error();
    retval.extend(build_enum(&entryset, zerocopy));
    retval.extend(build_impl(&entryset));

    Ok(retval)
}
