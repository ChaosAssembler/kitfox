use std::collections::HashMap;

use host_default::{derive_host_default, derive_host_default_arc, derive_host_default_rc};
use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote_spanned;
use syn::{
    parse::{Parse, ParseStream},
    parse_macro_input, parse_quote_spanned,
    punctuated::Punctuated,
};

use crate::try_flatten::{TryFlatMap, TryFlatten};

mod host_default;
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

fn field_to_member(field_idx: usize, field: &syn::Field) -> syn::Member {
    field
        .ident
        .clone()
        .map_or(syn::Member::Unnamed(field_idx.into()), syn::Member::Named)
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
                    if let syn::Meta::List(meta) = &attr.meta
                        && meta.path.is_ident("services")
                    {
                        return Some((move || {
                            let service_trait_paths: Services = syn::parse2(meta.tokens.clone())?;
                            Ok(service_trait_paths.trait_paths.into_iter().map(
                                move |service_trait_path| {
                                    (
                                        service_trait_path,
                                        field.ident.clone().map_or(
                                            syn::Member::Unnamed(field_idx.into()),
                                            syn::Member::Named,
                                        ),
                                    )
                                },
                            ))
                        })());
                    }
                    None
                })
                .try_flatten()
        })
        .collect()
}

#[proc_macro_derive(HostDefault, attributes(deferred))]
pub fn derive_host_default_impl(token_stream: TokenStream) -> TokenStream {
    derive_host_default(token_stream)
}
#[proc_macro_derive(HostDefaultRc, attributes(services, deferred))]
pub fn derive_host_default_rc_impl(token_stream: TokenStream) -> TokenStream {
    derive_host_default_rc(token_stream)
}
#[proc_macro_derive(HostDefaultArc, attributes(services, deferred))]
pub fn derive_host_default_arc_impl(token_stream: TokenStream) -> TokenStream {
    derive_host_default_arc(token_stream)
}

#[proc_macro_attribute]
pub fn service(args: TokenStream, token_stream: TokenStream) -> TokenStream {
    let span = Span::mixed_site();

    if !args.is_empty() {
        return syn::Error::new_spanned(
            proc_macro2::TokenStream::from(args),
            "The service attribute does not expect any arguments.",
        )
        .into_compile_error()
        .into();
    }

    let trait_item = syn::parse_macro_input!(token_stream as syn::ItemTrait);
    let trait_ident = &trait_item.ident;

    let feature_compat_impls = if cfg!(all(
        feature = "negative_impls",
        feature = "with_negative_coherence"
    )) {
        quote_spanned!(span => /* Everything is auto-implemented  */)
    } else {
        quote_spanned!(span =>
            impl<'__kitfox_s> ::kitfox::RcGetService<'__kitfox_s, ::std::rc::Rc<Self>> for dyn #trait_ident {
                fn rc_get_service(self: &'__kitfox_s ::std::rc::Rc<Self>) -> ::std::rc::Rc<Self> {
                    self.clone()
                }
            }
            impl<'__kitfox_s> ::kitfox::ArcGetService<'__kitfox_s, ::std::sync::Arc<Self>> for dyn #trait_ident {
                fn arc_get_service(self: &'__kitfox_s ::std::sync::Arc<Self>) -> ::std::sync::Arc<Self> {
                    self.clone()
                }
            }
            impl<'__kitfox_s> ::kitfox::RcGetService<'__kitfox_s, ::std::rc::Weak<Self>> for dyn #trait_ident {
                fn rc_get_service(self: &'__kitfox_s ::std::rc::Rc<Self>) -> ::std::rc::Weak<Self> {
                    ::std::rc::Rc::downgrade(self)
                }
            }
            impl<'__kitfox_s> ::kitfox::ArcGetService<'__kitfox_s, ::std::sync::Weak<Self>> for dyn #trait_ident {
                fn arc_get_service(self: &'__kitfox_s ::std::sync::Arc<Self>) -> ::std::sync::Weak<Self> {
                    ::std::sync::Arc::downgrade(self)
                }
            }
        )
    };

    quote_spanned!(span =>
        #trait_item
        impl ::kitfox::Service for dyn #trait_ident {}
        #feature_compat_impls
    )
    .into()
}

#[proc_macro_derive(GetService, attributes(services))]
pub fn derive_get_service_impl(token_stream: TokenStream) -> TokenStream {
    let span = Span::mixed_site();

    let struct_item = syn::parse_macro_input!(token_stream as syn::ItemStruct);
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
                    .map_or(syn::Member::Unnamed(field_idx.into()), syn::Member::Named),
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

    let get_host_with_service_impls = if cfg!(all(
        feature = "negative_impls",
        feature = "with_negative_coherence"
    )) {
        quote_spanned!(span => /* GetServiceWithHost is auto implemented*/)
    } else {
        let comp_services = comp_services.clone();
        let comp_service_member_types = comp_service_member_types.clone();
        let comp_service_members = comp_service_members.clone();
        quote_spanned!(span =>
            #(
                impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                    ::kitfox::GetServiceWithHost<
                        '__kitfox_s, '__kitfox_h,
                        &'__kitfox_s dyn #service_paths, __KITFOX_H
                    >
                for #struct_ident {
                    fn get_service_with_host(
                        &'__kitfox_s self,
                        _host: &'__kitfox_h __KITFOX_H
                    ) -> &'__kitfox_s dyn #service_paths {
                        self as _
                    }
                }
                impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                    ::kitfox::RcGetServiceWithHost<
                        '__kitfox_s, '__kitfox_h,
                        &'__kitfox_s dyn #service_paths, __KITFOX_H
                    >
                for #struct_ident {
                    fn rc_get_service_with_host(
                        self: &'__kitfox_s ::std::rc::Rc<Self>,
                        host: &'__kitfox_h __KITFOX_H
                    ) -> &'__kitfox_s dyn #service_paths {
                        &**self as _
                    }
                }
                impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                    ::kitfox::RcGetServiceWithHost<
                        '__kitfox_s, '__kitfox_h,
                        ::std::rc::Rc<dyn #service_paths>, __KITFOX_H
                    >
                for #struct_ident {
                    fn rc_get_service_with_host(
                        self: &'__kitfox_s ::std::rc::Rc<Self>,
                        host: &'__kitfox_h __KITFOX_H
                    ) -> ::std::rc::Rc<dyn #service_paths> {
                        self.clone() as _
                    }
                }
                impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                    ::kitfox::ArcGetServiceWithHost<
                        '__kitfox_s, '__kitfox_h,
                        &'__kitfox_s dyn #service_paths, __KITFOX_H
                    >
                for #struct_ident {
                    fn arc_get_service_with_host(
                        self: &'__kitfox_s ::std::sync::Arc<Self>,
                        host: &'__kitfox_h __KITFOX_H
                    ) -> &'__kitfox_s dyn #service_paths {
                        &**self as _
                    }
                }
                impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                    ::kitfox::ArcGetServiceWithHost<
                        '__kitfox_s, '__kitfox_h,
                        ::std::sync::Arc<dyn #service_paths>, __KITFOX_H
                    > for #struct_ident {
                    fn arc_get_service_with_host(
                        self: &'__kitfox_s ::std::sync::Arc<Self>,
                        host: &'__kitfox_h __KITFOX_H
                    ) -> ::std::sync::Arc<dyn #service_paths> {
                        self.clone() as _
                    }
                }
                impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                    ::kitfox::RcGetServiceWithHost<
                        '__kitfox_s, '__kitfox_h,
                        ::std::rc::Weak<dyn #service_paths>, __KITFOX_H
                    > for #struct_ident {
                    fn rc_get_service_with_host(
                        self: &'__kitfox_s ::std::rc::Rc<Self>,
                        host: &'__kitfox_h __KITFOX_H
                    ) -> ::std::rc::Weak<dyn #service_paths> {
                        ::std::rc::Rc::downgrade(self) as _
                    }
                }
                impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                    ::kitfox::ArcGetServiceWithHost<
                        '__kitfox_s, '__kitfox_h,
                        ::std::sync::Weak<dyn #service_paths>, __KITFOX_H
                    > for #struct_ident {
                    fn arc_get_service_with_host(
                        self: &'__kitfox_s ::std::sync::Arc<Self>,
                        host: &'__kitfox_h __KITFOX_H
                    ) -> ::std::sync::Weak<dyn #service_paths> {
                        ::std::sync::Arc::downgrade(self) as _
                    }
                }
                impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                    ::kitfox::RcWeakGetServiceWithHost<
                        '__kitfox_s, '__kitfox_h,
                        ::std::rc::Weak<dyn #service_paths>, __KITFOX_H
                    > for #struct_ident {
                    fn rc_weak_get_service_with_host(
                        this: &'__kitfox_s ::std::rc::Weak<Self>,
                        host: &'__kitfox_h __KITFOX_H
                    ) -> ::std::rc::Weak<dyn #service_paths> {
                        this.clone() as _
                    }
                }
                impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                    ::kitfox::ArcWeakGetServiceWithHost<
                        '__kitfox_s, '__kitfox_h,
                        ::std::sync::Weak<dyn #service_paths>, __KITFOX_H
                    > for #struct_ident {
                    fn arc_weak_get_service_with_host(
                        this: &'__kitfox_s ::std::sync::Weak<Self>,
                        host: &'__kitfox_h __KITFOX_H
                    ) -> ::std::sync::Weak<dyn #service_paths> {
                        this.clone() as _
                    }
                }
            )*
            #(
                impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                    ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_h, &'__kitfox_s dyn #comp_services, __KITFOX_H>
                for #struct_ident
                    where
                        #comp_service_member_types:
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, &'__kitfox_s dyn #comp_services, Self>
                {
                    fn get_service_with_host(&'__kitfox_s self, _host: &'__kitfox_h __KITFOX_H) -> &'__kitfox_s dyn #comp_services {
                        <#comp_service_member_types
                        as ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, &'__kitfox_s dyn #comp_services, Self>>
                            ::get_service_with_host(
                                &self.#comp_service_members, self
                            )
                    }
                }
                impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                    ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_h, ::std::rc::Rc<dyn #comp_services>, __KITFOX_H>
                for #struct_ident
                    where
                        #comp_service_member_types:
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Rc<dyn #comp_services>, Self>
                {
                    fn get_service_with_host(&'__kitfox_s self, _host: &'__kitfox_h __KITFOX_H) -> ::std::rc::Rc<dyn #comp_services> {
                        <#comp_service_member_types as
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Rc<dyn #comp_services>, Self>>
                            ::get_service_with_host(
                                &self.#comp_service_members, self
                            )
                    }
                }
                impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                    ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_h, ::std::sync::Arc<dyn #comp_services>, __KITFOX_H>
                for #struct_ident
                    where
                        #comp_service_member_types:
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Arc<dyn #comp_services>, Self>
                {
                    fn get_service_with_host(&'__kitfox_s self, _host: &'__kitfox_h __KITFOX_H) -> ::std::sync::Arc<dyn #comp_services> {
                        <#comp_service_member_types as
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Arc<dyn #comp_services>, Self>>
                            ::get_service_with_host(
                                &self.#comp_service_members, self
                            )
                    }
                }
                impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                    ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_h, ::std::rc::Weak<dyn #comp_services>, __KITFOX_H>
                for #struct_ident
                    where
                        #comp_service_member_types:
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Weak<dyn #comp_services>, Self>
                {
                    fn get_service_with_host(&'__kitfox_s self, _host: &'__kitfox_h __KITFOX_H) -> ::std::rc::Weak<dyn #comp_services> {
                        <#comp_service_member_types as
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Weak<dyn #comp_services>, Self>>
                            ::get_service_with_host(
                                &self.#comp_service_members, self
                            )
                    }
                }
                impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                    ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_h, ::std::sync::Weak<dyn #comp_services>, __KITFOX_H>
                for #struct_ident
                    where
                        #comp_service_member_types:
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Weak<dyn #comp_services>, Self>
                {
                    fn get_service_with_host(&'__kitfox_s self, _host: &'__kitfox_h __KITFOX_H) -> ::std::sync::Weak<dyn #comp_services> {
                        <#comp_service_member_types as
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Weak<dyn #comp_services>, Self>>
                            ::get_service_with_host(
                                &self.#comp_service_members, self
                            )
                    }
                }
            )*
        )
    };

    quote_spanned!(span =>
        #(
            impl<'__kitfox_s> ::kitfox::GetService<'__kitfox_s, &'__kitfox_s dyn #service_paths> for #struct_ident {
                fn get_service(&'__kitfox_s self) -> &'__kitfox_s dyn #service_paths {
                    self as _
                }
            }
            impl<'__kitfox_s> ::kitfox::RcGetService<'__kitfox_s, ::std::rc::Rc<dyn #service_paths>> for #struct_ident {
                fn rc_get_service(self: &'__kitfox_s ::std::rc::Rc<Self>) -> ::std::rc::Rc<dyn #service_paths> {
                    self.clone() as _
                }
            }
            impl<'__kitfox_s> ::kitfox::ArcGetService<'__kitfox_s, ::std::sync::Arc<dyn #service_paths>> for #struct_ident {
                fn arc_get_service(self: &'__kitfox_s ::std::sync::Arc<Self>) -> ::std::sync::Arc<dyn #service_paths> {
                    self.clone() as _
                }
            }
            impl<'__kitfox_s> ::kitfox::RcGetService<'__kitfox_s, ::std::rc::Weak<dyn #service_paths>> for #struct_ident {
                fn rc_get_service(self: &'__kitfox_s ::std::rc::Rc<Self>) -> ::std::rc::Weak<dyn #service_paths> {
                    ::std::rc::Rc::downgrade(self) as _
                }
            }
            impl<'__kitfox_s> ::kitfox::ArcGetService<'__kitfox_s, ::std::sync::Weak<dyn #service_paths>> for #struct_ident {
                fn arc_get_service(self: &'__kitfox_s ::std::sync::Arc<Self>) -> ::std::sync::Weak<dyn #service_paths> {
                    ::std::sync::Arc::downgrade(self) as _
                }
            }
            impl<'__kitfox_s> ::kitfox::RcWeakGetService<'__kitfox_s, ::std::rc::Weak<dyn #service_paths>> for #struct_ident {
                fn rc_weak_get_service(this: &'__kitfox_s ::std::rc::Weak<Self>) -> ::std::rc::Weak<dyn #service_paths> {
                    this.clone() as _
                }
            }
            impl<'__kitfox_s> ::kitfox::ArcWeakGetService<'__kitfox_s, ::std::sync::Weak<dyn #service_paths>> for #struct_ident {
                fn arc_weak_get_service(this: &'__kitfox_s ::std::sync::Weak<Self>) -> ::std::sync::Weak<dyn #service_paths> {
                    this.clone() as _
                }
            }
        )*
        #(
            impl<'__kitfox_s> ::kitfox::GetService<'__kitfox_s, &'__kitfox_s dyn #comp_services> for #struct_ident
                where
                    #comp_service_member_types:
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, &'__kitfox_s dyn #comp_services, Self>
            {
                fn get_service(&'__kitfox_s self) -> &'__kitfox_s dyn #comp_services {
                    <#comp_service_member_types
                     as ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, &'__kitfox_s dyn #comp_services, Self>>
                        ::get_service_with_host(
                            &self.#comp_service_members, self
                        )
                }
            }
            impl<'__kitfox_s> ::kitfox::GetService<'__kitfox_s, ::std::rc::Rc<dyn #comp_services>> for #struct_ident
                where
                    #comp_service_member_types:
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Rc<dyn #comp_services>, Self>
            {
                fn get_service(&'__kitfox_s self) -> ::std::rc::Rc<dyn #comp_services> {
                    <#comp_service_member_types as
                     ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Rc<dyn #comp_services>, Self>>
                        ::get_service_with_host(
                            &self.#comp_service_members, self
                        )
                }
            }
            impl<'__kitfox_s> ::kitfox::GetService<'__kitfox_s, ::std::sync::Arc<dyn #comp_services>> for #struct_ident
                where
                    #comp_service_member_types:
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Arc<dyn #comp_services>, Self>
            {
                fn get_service(&'__kitfox_s self) -> ::std::sync::Arc<dyn #comp_services> {
                    <#comp_service_member_types as
                     ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Arc<dyn #comp_services>, Self>>
                        ::get_service_with_host(
                            &self.#comp_service_members, self
                        )
                }
            }
            impl<'__kitfox_s> ::kitfox::GetService<'__kitfox_s, ::std::rc::Weak<dyn #comp_services>> for #struct_ident
                where
                    #comp_service_member_types:
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Weak<dyn #comp_services>, Self>
            {
                fn get_service(&'__kitfox_s self) -> ::std::rc::Weak<dyn #comp_services> {
                    <#comp_service_member_types as
                     ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Weak<dyn #comp_services>, Self>>
                        ::get_service_with_host(
                            &self.#comp_service_members, self
                        )
                }
            }
            impl<'__kitfox_s> ::kitfox::GetService<'__kitfox_s, ::std::sync::Weak<dyn #comp_services>> for #struct_ident
                where
                    #comp_service_member_types:
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Weak<dyn #comp_services>, Self>
            {
                fn get_service(&'__kitfox_s self) -> ::std::sync::Weak<dyn #comp_services> {
                    <#comp_service_member_types as
                     ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Weak<dyn #comp_services>, Self>>
                        ::get_service_with_host(
                            &self.#comp_service_members, self
                        )
                }
            }
        )*

        #get_host_with_service_impls
    )
    .into()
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
