//! Proc-macro derives and attributes for the `kitfox` dependency injection crate.
//!
//! This crate is re-exported by `kitfox`.

use host_default::{
    derive_host_default_arc_impl, derive_host_default_impl, derive_host_default_rc_impl,
};
use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote_spanned;
use syn::{parse_macro_input, parse_quote_spanned};

#[macro_use]
mod macros;

mod get_service;
mod host;
mod host_default;
mod service;
mod service_member_map;
mod try_flatten;

fn field_to_member(field_idx: usize, field: &syn::Field) -> syn::Member {
    field
        .ident
        .clone()
        .map_or(syn::Member::Unnamed(field_idx.into()), syn::Member::Named)
}

#[proc_macro_derive(HostDefault, attributes(deferred))]
pub fn derive_host_default(token_stream: TokenStream) -> TokenStream {
    derive_host_default_impl(token_stream)
}
#[proc_macro_derive(HostDefaultRc, attributes(services, deferred))]
pub fn derive_host_default_rc(token_stream: TokenStream) -> TokenStream {
    derive_host_default_rc_impl(token_stream)
}
#[proc_macro_derive(HostDefaultArc, attributes(services, deferred))]
pub fn derive_host_default_arc(token_stream: TokenStream) -> TokenStream {
    derive_host_default_arc_impl(token_stream)
}

#[proc_macro_attribute]
pub fn host(args: TokenStream, token_stream: TokenStream) -> TokenStream {
    host::host_impl(args, token_stream)
}

#[proc_macro_attribute]
pub fn service(args: TokenStream, token_stream: TokenStream) -> TokenStream {
    service::service_impl(args, token_stream)
}

#[proc_macro_derive(GetService, attributes(services))]
pub fn derive_get_service(token_stream: TokenStream) -> TokenStream {
    get_service::derive_get_service_impl(token_stream)
}

#[proc_macro_derive(NewWithHost, attributes(default))]
pub fn derive_new_with_host_impl(token_stream: TokenStream) -> TokenStream {
    struct Field<'f> {
        syn_field: &'f syn::Field,
        default_init: bool,
    }

    let span = Span::mixed_site();

    let struct_item = parse_macro_input!(token_stream as syn::ItemStruct);
    let struct_ident = &struct_item.ident;

    let fields = struct_item.fields.iter().map(|syn_field| Field {
        syn_field,
        default_init: syn_field
            .attrs
            .iter()
            .any(|attr| attr.path().is_ident("default")),
    });

    let req_get_service_types = fields
        .clone()
        .filter(|field| !field.default_init)
        .map(|field| &field.syn_field.ty);

    let get_service_exprs = fields.clone().map(|field| {
        let field_type = &field.syn_field.ty;
        if field.default_init {
            quote_spanned!(span => <#field_type as ::std::default::Default>::default())
        } else {
            quote_spanned!(span => <__KITFOX_H as ::kitfox::GetService<#field_type>>::get_service(host))
        }
    });

    let self_expr: syn::Expr = match &struct_item.fields {
        syn::Fields::Named(fields) => {
            let field_idents = fields
                .named
                .iter()
                .map(|field| field.ident.as_ref().unwrap());

            parse_quote_spanned!(span =>
                Self {
                    #(
                        #field_idents: #get_service_exprs,
                    )*
                }
            )
        }
        syn::Fields::Unnamed(_) => {
            parse_quote_spanned!(span =>
                Self ( #(#get_service_exprs),* )
            )
        }
        syn::Fields::Unit => {
            parse_quote_spanned!(span =>Self)
        }
    };

    quote_spanned!(span =>
        impl<'__kitfox_h, __KITFOX_H> ::kitfox::NewWithHost<'__kitfox_h, __KITFOX_H> for #struct_ident
        where #(
            __KITFOX_H:
                ::kitfox::GetService<'__kitfox_h, #req_get_service_types>,
        )*
        {
            fn new_with_host(host: &'__kitfox_h __KITFOX_H) -> Self {
                #self_expr
            }
        }
    )
    .into()
}
