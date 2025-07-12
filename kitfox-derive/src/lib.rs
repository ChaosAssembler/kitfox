use std::collections::HashMap;

use proc_macro::TokenStream;
use quote::quote;
use syn::{
    parse::{Parse, ParseStream},
    parse_macro_input, parse_quote,
    punctuated::Punctuated,
};

use crate::try_flatten::{TryFlatMap, TryFlatten};

mod try_flatten;

struct Services {
    trait_paths: Punctuated<syn::Path, syn::Token![,]>,
}
impl Parse for Services {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Ok(Self {
            trait_paths: Punctuated::parse_terminated(input)?,
        })
    }
}

macro_rules! proc_try {
    ($res_expr:expr) => {
        match ($res_expr) {
            Ok(ok) => ok,
            Err(err) => return err.to_compile_error().into(),
        }
    };
}

fn gen_service_member_map(
    struct_item: &syn::ItemStruct,
) -> syn::Result<HashMap<syn::Path, syn::Member>> {
    struct_item
        .fields
        .iter()
        .enumerate()
        .flat_map(|(field_idx, field)| {
            field
                .attrs
                .iter()
                .filter_map(move |attr| {
                    if let syn::Meta::List(meta) = &attr.meta {
                        if let Some(ident) = meta.path.get_ident() {
                            if ident == "services" {
                                return Some((move || {
                                    let service_trait_paths: Services =
                                        syn::parse2(meta.tokens.clone())?;
                                    Ok(service_trait_paths.trait_paths.into_iter().map(
                                        move |service_trait_path| {
                                            (
                                                service_trait_path,
                                                field
                                                    .ident
                                                    .clone()
                                                    .map(syn::Member::Named)
                                                    .unwrap_or(syn::Member::Unnamed(
                                                        field_idx.into(),
                                                    )),
                                            )
                                        },
                                    ))
                                })());
                            }
                        }
                    }
                    None
                })
                .try_flatten()
        })
        .collect()
}

#[proc_macro_derive(HostDefault, attributes(services))]
pub fn derive_host_default_impl(token_stream: TokenStream) -> TokenStream {
    let struct_item = parse_macro_input!(token_stream as syn::ItemStruct);
    let struct_ident = &struct_item.ident;
    let field_members = struct_item
        .fields
        .iter()
        .enumerate()
        .map(|(field_idx, field)| {
            field
                .ident
                .clone()
                .map(syn::Member::Named)
                .unwrap_or(syn::Member::Unnamed(field_idx.into()))
        });
    let field_types = struct_item.fields.iter().map(|field| &field.ty);

    let build_member_inner_or_init_expr = field_members.map(|member| -> syn::Expr {
        parse_quote!(
            build_host.#member.take().unwrap_or_else(|| ::kitfox::module::Module::new(&build_host))
        )
    });

    let service_member_map = proc_try!(gen_service_member_map(&struct_item));
    let services = service_member_map.keys();
    let service_members = service_member_map.values();

    let (build_host_struct_item, self_host_expr): (syn::ItemStruct, syn::ExprStruct) =
        match &struct_item.fields {
            syn::Fields::Named(fields) => {
                let field_idents = fields
                    .named
                    .iter()
                    .map(|field| field.ident.as_ref().unwrap());
                let field_idents_clone = field_idents.clone();
                (
                    parse_quote!(
                        struct BuildHost {
                            #(#field_idents: ::std::cell::OnceCell<#field_types>,)*
                        }
                    ),
                    parse_quote!(
                        Self {
                            #(#field_idents_clone: #build_member_inner_or_init_expr,)*
                        }
                    ),
                )
            }
            syn::Fields::Unnamed(_) => (
                parse_quote!(
                    struct BuildHost(#(#field_types),*);
                ),
                parse_quote!(
                    Self(#(#build_member_inner_or_init_expr),*)
                ),
            ),
            syn::Fields::Unit => (
                parse_quote!(
                    struct BuildHost;
                ),
                parse_quote!(Self),
            ),
        };

    quote!(
        impl ::std::default::Default for #struct_ident {
            fn default() -> Self {
                #[derive(::std::default::Default)]
                #build_host_struct_item
                impl ::kitfox::host::Host for BuildHost {
                    fn get_module_dyn(&self, service_type_id: ::std::any::TypeId)
                        -> ::std::option::Option<&dyn ::kitfox::module::AsService>
                    {
                        #(
                            if ::std::any::TypeId::of::<dyn #services>() == service_type_id {
                                return ::std::option::Option::Some(
                                    self.#service_members.get_or_init(|| ::kitfox::module::Module::new(self))
                                );
                            }
                        )*
                        ::std::option::Option::None
                    }
                }

                let mut build_host = BuildHost::default();

                #self_host_expr
            }
        }
    ).into()
}

#[proc_macro_derive(Host, attributes(services))]
pub fn derive_host_impl(token_stream: TokenStream) -> TokenStream {
    let struct_item = parse_macro_input!(token_stream as syn::ItemStruct);
    let struct_ident = &struct_item.ident;

    let service_member_map = proc_try!(gen_service_member_map(&struct_item));

    let services = service_member_map.keys();
    let service_members = service_member_map.values();

    quote!(
        impl ::kitfox::host::Host for #struct_ident {
            fn get_module_dyn(&self, service_type_id: ::std::any::TypeId)
                -> ::std::option::Option<&dyn ::kitfox::module::AsService>
            {
                #(
                    if ::std::any::TypeId::of::<dyn #services>() == service_type_id {
                        return ::std::option::Option::Some(&self.#service_members);
                    }
                )*
                ::std::option::Option::None
            }
        }
    )
    .into()
}

#[proc_macro_derive(Module, attributes(services))]
pub fn derive_module_impl(token_stream: TokenStream) -> TokenStream {
    let struct_item = parse_macro_input!(token_stream as syn::ItemStruct);
    let struct_ident = &struct_item.ident;

    let field_members = struct_item
        .fields
        .iter()
        .enumerate()
        .map(|(field_idx, field)| {
            field
                .ident
                .clone()
                .map(syn::Member::Named)
                .unwrap_or(syn::Member::Unnamed(field_idx.into()))
        });
    let field_types = struct_item.fields.iter().map(|field| &field.ty);

    let service_paths: Vec<syn::Path> = proc_try!(
        struct_item
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("services"))
            .try_flat_map(|attr| {
                attr.parse_args_with(Punctuated::<syn::Path, syn::Token![,]>::parse_terminated)
            })
            .collect()
    );

    quote!(
        impl ::kitfox::module::Module for #struct_ident {
            fn new(host: &dyn ::kitfox::host::Host) -> Self
            where
                Self: ::std::marker::Sized,
            {
                use ::kitfox::host::HostExt;
                Self {
                    #(
                        #field_members: host
                            .get_rc_service::<#field_types>()
                            .expect(concat!("service '", stringify!(#field_types), "' is not availible"))
                            .clone()
                    ),*
                }
            }
        }
        impl ::kitfox::module::AsService for #struct_ident {
            fn as_service(&self, service_trait_id: ::std::any::TypeId)
                -> ::std::option::Option<DynServiceRef>
            {
                #(
                    if service_trait_id == ::std::any::TypeId::of::<dyn #service_paths>() {
                        return Some(::kitfox::service::DynServiceRef::new::<dyn #service_paths>(self))
                    }
                )*
                None
            }
        }
        impl Service for CliRunner {}
    )
    .into()
}
