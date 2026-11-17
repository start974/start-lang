//! `#[derive(Spanned)]` for an enum whose variants each hold one `Spanned`:
//! its span, the one of the variant at hand.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as Tokens;
use quote::quote;
use syn::{Data, DeriveInput, Fields, Ident, parse_macro_input};

#[proc_macro_derive(Spanned)]
pub fn derive_spanned(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    spanned(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// the impl of `Spanned` for `input`, or why it has none
fn spanned(input: &DeriveInput) -> syn::Result<Tokens> {
    let variants = variants(input)?;
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let span = call(&variants, quote! { ::location::Spanned::span });
    Ok(quote! {
        impl #impl_generics ::location::Spanned for #name #ty_generics #where_clause {
            fn span(&self) -> ::location::Span { #span }
        }
    })
}

/// the variants of `input`, an enum whose variants each hold one field
fn variants(input: &DeriveInput) -> syn::Result<Vec<&Ident>> {
    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "`Spanned` is derived for an enum only",
        ));
    };
    data.variants
        .iter()
        .map(|variant| match &variant.fields {
            Fields::Unnamed(fields) if fields.unnamed.len() == 1 => Ok(&variant.ident),
            _ => Err(syn::Error::new_spanned(
                variant,
                "each variant holds one `Spanned`: `Variant(Error)`",
            )),
        })
        .collect()
}

/// `method` called on the field of the variant at hand
fn call(variants: &[&Ident], method: Tokens) -> Tokens {
    let arms = variants
        .iter()
        .map(|variant| quote! { Self::#variant(error) => #method(error) });
    quote! { match self { #(#arms,)* } }
}
