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
            build_host.#member.take().unwrap_or_else(|| NewWithHost::new_with_host(&build_host))
        )
    });

    let member_type_map: HashMap<syn::Member, &syn::Type> = struct_item
        .fields
        .iter()
        .enumerate()
        .map(|(field_idx, field)| {
            (
                field
                    .ident
                    .clone()
                    .map(syn::Member::Named)
                    .unwrap_or(syn::Member::Unnamed(field_idx.into())),
                &field.ty,
            )
        })
        .collect();

    let comp_service_member_map = proc_try!(gen_service_member_map(&struct_item));

    let comp_services = comp_service_member_map.keys();
    let comp_service_members = comp_service_member_map.values();
    let comp_service_member_types = comp_service_member_map
        .values()
        .map(|member| &member_type_map[member]);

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
                            #(
                                #field_idents: ::std::cell::OnceCell<#field_types>,
                            )*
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
                    struct BuildHost(#(::std::cell::OnceCell<#field_types>),*);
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
                #(
                    impl<'s> ::kitfox::GetService<'s, &'s dyn #comp_services> for BuildHost {
                        fn get_service(&'s self) -> &'s dyn #comp_services {
                            self.#comp_service_members
                                .get_or_init(|| NewWithHost::new_with_host(self))
                                .get_service()
                        }
                    }
                    impl<'s> ::kitfox::GetService<'s, ::std::rc::Rc<dyn #comp_services>> for BuildHost
                        where
                            #comp_service_member_types:
                                ::kitfox::GetService<'s, ::std::rc::Rc<dyn #comp_services>>
                    {
                        fn get_service(&'s self) -> ::std::rc::Rc<dyn #comp_services> {
                            self.#comp_service_members
                                .get_or_init(|| NewWithHost::new_with_host(self))
                                .get_service()
                        }
                    }
                )*

                let mut build_host = BuildHost::default();

                #self_host_expr
            }
        }
    )
    .into()
}

#[proc_macro_derive(GetService, attributes(services, deferred))]
pub fn derive_get_service_impl(token_stream: TokenStream) -> TokenStream {
    let struct_item = parse_macro_input!(token_stream as syn::ItemStruct);
    let struct_ident = &struct_item.ident;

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

    let member_type_map: HashMap<syn::Member, &syn::Type> = struct_item
        .fields
        .iter()
        .enumerate()
        .map(|(field_idx, field)| {
            (
                field
                    .ident
                    .clone()
                    .map(syn::Member::Named)
                    .unwrap_or(syn::Member::Unnamed(field_idx.into())),
                &field.ty,
            )
        })
        .collect();

    let comp_service_member_map = proc_try!(gen_service_member_map(&struct_item));

    let comp_services = comp_service_member_map.keys();
    let comp_service_members = comp_service_member_map.values();
    let comp_service_member_types = comp_service_member_map
        .values()
        .map(|member| &member_type_map[member]);

    quote!(
        #(
            impl<'s> ::kitfox::GetService<'s, &'s dyn #service_paths> for #struct_ident {
                fn get_service(&'s self) -> &'s dyn #service_paths {
                    self
                }
            }
            impl<'s> ::kitfox::RcGetService<'s, ::std::rc::Rc<dyn #service_paths>> for #struct_ident {
                fn rc_get_service(self: &'s ::std::rc::Rc<Self>) -> ::std::rc::Rc<dyn #service_paths> {
                    self.clone()
                }
            }
        )*
        #(
            impl<'s> ::kitfox::GetService<'s, &'s dyn #comp_services> for #struct_ident {
                fn get_service(&'s self) -> &'s dyn #comp_services {
                    self.#comp_service_members.get_service()
                }
            }
            impl<'s> ::kitfox::GetService<'s, ::std::rc::Rc<dyn #comp_services>> for #struct_ident
                where
                    #comp_service_member_types:
                        ::kitfox::GetService<'s, ::std::rc::Rc<dyn #comp_services>>
            {
                fn get_service(&'s self) -> ::std::rc::Rc<dyn #comp_services> {
                    self.#comp_service_members.get_service()
                }
            }
        )*
    )
    .into()
}

#[proc_macro_derive(NewWithHost, attributes(services))]
pub fn derive_new_with_host_impl(token_stream: TokenStream) -> TokenStream {
    let struct_item = parse_macro_input!(token_stream as syn::ItemStruct);
    let struct_ident = &struct_item.ident;

    let field_types = struct_item.fields.iter().map(|field| &field.ty);

    let self_expr: syn::Expr = match &struct_item.fields {
        syn::Fields::Named(fields) => {
            let field_idents = fields
                .named
                .iter()
                .map(|field| field.ident.as_ref().unwrap());
            syn::parse_quote!(
                Self {
                    #(
                        #field_idents: host.get_service(),
                    )*
                }
            )
        }
        syn::Fields::Unnamed(fields) => {
            let get_service_exprs = (0..fields.unnamed.len()).map(|_| quote!(host.get_service()));
            syn::parse_quote!(
                Self ( #(#get_service_exprs),* )
            )
        }
        syn::Fields::Unit => {
            syn::parse_quote!(Self)
        }
    };

    quote!(
        impl<'h, Host> ::kitfox::NewWithHost<'h, Host> for #struct_ident
        where #(
            Host:
                ::kitfox::GetService<'h, #field_types>,
        )*
        {
            fn new_with_host(host: &'h Host) -> Self {
                #self_expr
            }
        }
    )
    .into()
}
