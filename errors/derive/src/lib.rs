//! `#[derive(Diagnostic)]` for an enum whose variants each hold one
//! `Diagnostic`: `Spanned` and every method of `Diagnostic` delegated to the
//! variant at hand.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as Tokens;
use quote::quote;
use syn::{Data, DeriveInput, Fields, Ident, parse_macro_input};

#[proc_macro_derive(Diagnostic)]
pub fn derive_diagnostic(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    derive(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// the impls of `Spanned` and `Diagnostic` for `input`, or why it has none
fn derive(input: &DeriveInput) -> syn::Result<Tokens> {
    let variants = variants(input)?;
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    let span = call(&variants, quote! { ::errors::__private::Spanned::span });
    let code = call(&variants, quote! { ::errors::Diagnostic::code });
    let title = call(&variants, quote! { ::errors::Diagnostic::title });
    let text = call(&variants, quote! { ::errors::Diagnostic::text });
    let expected = call(&variants, quote! { ::errors::Diagnostic::expected });
    let found = call(&variants, quote! { ::errors::Diagnostic::found });
    let recovery = call(&variants, quote! { ::errors::Diagnostic::recovery });
    let help = call(&variants, quote! { ::errors::Diagnostic::help });
    Ok(quote! {
        impl #impl_generics ::errors::__private::Spanned for #name #ty_generics #where_clause {
            fn span(&self) -> ::errors::__private::Span { #span }
        }

        impl #impl_generics ::errors::Diagnostic for #name #ty_generics #where_clause {
            fn code(&self) -> i32 { #code }
            fn title(&self) -> ::errors::Message { #title }
            fn text(&self) -> ::errors::Message { #text }
            fn expected(&self) -> ::errors::Message { #expected }
            fn found(&self) -> ::errors::Message { #found }
            fn recovery(&self) -> ::errors::Message { #recovery }
            fn help(&self) -> ::errors::Message { #help }
        }
    })
}

/// the variants of `input`, an enum whose variants each hold one field
fn variants(input: &DeriveInput) -> syn::Result<Vec<&Ident>> {
    let Data::Enum(data) = &input.data else {
        return Err(syn::Error::new_spanned(
            &input.ident,
            "`Diagnostic` is derived for an enum only",
        ));
    };
    data.variants
        .iter()
        .map(|variant| match &variant.fields {
            Fields::Unnamed(fields) if fields.unnamed.len() == 1 => Ok(&variant.ident),
            _ => Err(syn::Error::new_spanned(
                variant,
                "each variant holds one `Diagnostic`: `Variant(Error)`",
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
