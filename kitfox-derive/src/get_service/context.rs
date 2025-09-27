use std::collections::HashMap;

use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote_spanned;
use syn::{
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
};

use crate::try_flatten::{TryFlatMap, TryFlatten};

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

pub(super) struct DeriveGetServiceContext<'a> {
    span: Span,
    struct_item: &'a syn::ItemStruct,
}

impl<'a> DeriveGetServiceContext<'a> {
    pub(super) fn new(span: Span, struct_item: &'a syn::ItemStruct) -> Self {
        Self { span, struct_item }
    }
    pub(super) fn run(&self) -> syn::Result<TokenStream> {
        let service_paths: Vec<syn::Path> = self.service_paths()?;

        let member_type_map: HashMap<syn::Member, &syn::Type> = self.member_type_map();

        let comp_service_member_map = self.service_member_map()?;

        let comp_services = comp_service_member_map.keys();
        let comp_service_members = comp_service_member_map.values();
        let comp_service_member_types = comp_service_member_map
            .values()
            .map(|member| member_type_map[member]);

        let get_service_ty_impls = self.get_service_ty_impls(&service_paths);
        let get_service_member_impls = self.get_service_member_impls(
            comp_services.clone(),
            comp_service_members.clone(),
            comp_service_member_types.clone(),
        );

        let get_service_with_host_ty_impls = self.get_service_with_host_ty_impls(&service_paths);
        let get_service_with_host_member_impls = self.get_service_with_host_member_impls(
            comp_services.clone(),
            comp_service_members.clone(),
            comp_service_member_types.clone(),
        );

        Ok(quote_spanned!(self.span =>
            #get_service_ty_impls
            #get_service_member_impls

            #get_service_with_host_ty_impls
            #get_service_with_host_member_impls
        )
        .into())
    }

    fn get_service_ty_impls(&self, service_paths: &Vec<syn::Path>) -> proc_macro2::TokenStream {
        let struct_ident: &syn::Ident = &self.struct_item.ident;
        quote_spanned!(self.span =>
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
        )
    }

    fn get_service_member_impls<'i>(
        &self,
        comp_services: impl Iterator<Item = &'i syn::Path>,
        comp_service_members: impl Iterator<Item = &'i syn::Member>,
        comp_service_member_types: impl Iterator<Item = &'i syn::Type>,
    ) -> proc_macro2::TokenStream {
        let struct_ident: &syn::Ident = &self.struct_item.ident;
        quote_spanned!(self.span =>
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
        )
    }

    fn get_service_with_host_ty_impls(
        &self,
        service_paths: &Vec<syn::Path>,
    ) -> proc_macro2::TokenStream {
        let struct_ident: &syn::Ident = &self.struct_item.ident;
        if cfg!(all(
            feature = "negative_impls",
            feature = "with_negative_coherence"
        )) {
            quote_spanned!(self.span => /* GetServiceWithHost is auto implemented*/)
        } else {
            quote_spanned!(self.span =>
                #(
                    impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_h,
                                                     &'__kitfox_s dyn #service_paths, __KITFOX_H>
                    for #struct_ident {
                        fn get_service_with_host(
                            &'__kitfox_s self, _host: &'__kitfox_h __KITFOX_H
                        ) -> &'__kitfox_s dyn #service_paths {
                            self as _
                        }
                    }
                    impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                        ::kitfox::RcGetServiceWithHost<'__kitfox_s, '__kitfox_h,
                                                       &'__kitfox_s dyn #service_paths, __KITFOX_H>
                    for #struct_ident {
                        fn rc_get_service_with_host(
                            self: &'__kitfox_s ::std::rc::Rc<Self>, host: &'__kitfox_h __KITFOX_H
                        ) -> &'__kitfox_s dyn #service_paths {
                            &**self as _
                        }
                    }
                    impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                        ::kitfox::RcGetServiceWithHost<'__kitfox_s, '__kitfox_h,
                                                       ::std::rc::Rc<dyn #service_paths>, __KITFOX_H>
                    for #struct_ident {
                        fn rc_get_service_with_host(
                            self: &'__kitfox_s ::std::rc::Rc<Self>, host: &'__kitfox_h __KITFOX_H
                        ) -> ::std::rc::Rc<dyn #service_paths> {
                            self.clone() as _
                        }
                    }
                    impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                        ::kitfox::ArcGetServiceWithHost<'__kitfox_s, '__kitfox_h,
                                                        &'__kitfox_s dyn #service_paths, __KITFOX_H>
                    for #struct_ident {
                        fn arc_get_service_with_host(
                            self: &'__kitfox_s ::std::sync::Arc<Self>, host: &'__kitfox_h __KITFOX_H
                        ) -> &'__kitfox_s dyn #service_paths {
                            &**self as _
                        }
                    }
                    impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                        ::kitfox::ArcGetServiceWithHost<'__kitfox_s, '__kitfox_h,
                                                        ::std::sync::Arc<dyn #service_paths>, __KITFOX_H>
                    for #struct_ident {
                        fn arc_get_service_with_host(
                            self: &'__kitfox_s ::std::sync::Arc<Self>, host: &'__kitfox_h __KITFOX_H
                        ) -> ::std::sync::Arc<dyn #service_paths> {
                            self.clone() as _
                        }
                    }
                    impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                        ::kitfox::RcGetServiceWithHost<'__kitfox_s, '__kitfox_h,
                                                       ::std::rc::Weak<dyn #service_paths>, __KITFOX_H>
                    for #struct_ident {
                        fn rc_get_service_with_host(
                            self: &'__kitfox_s ::std::rc::Rc<Self>, host: &'__kitfox_h __KITFOX_H
                        ) -> ::std::rc::Weak<dyn #service_paths> {
                            ::std::rc::Rc::downgrade(self) as _
                        }
                    }
                    impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                        ::kitfox::ArcGetServiceWithHost<'__kitfox_s, '__kitfox_h,
                                                        ::std::sync::Weak<dyn #service_paths>, __KITFOX_H>
                    for #struct_ident {
                        fn arc_get_service_with_host(
                            self: &'__kitfox_s ::std::sync::Arc<Self>, host: &'__kitfox_h __KITFOX_H
                        ) -> ::std::sync::Weak<dyn #service_paths> {
                            ::std::sync::Arc::downgrade(self) as _
                        }
                    }
                    impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                        ::kitfox::RcWeakGetServiceWithHost<'__kitfox_s, '__kitfox_h,
                                                           ::std::rc::Weak<dyn #service_paths>, __KITFOX_H>
                    for #struct_ident {
                        fn rc_weak_get_service_with_host(
                            this: &'__kitfox_s ::std::rc::Weak<Self>, host: &'__kitfox_h __KITFOX_H
                        ) -> ::std::rc::Weak<dyn #service_paths> {
                            this.clone() as _
                        }
                    }
                    impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                        ::kitfox::ArcWeakGetServiceWithHost<'__kitfox_s, '__kitfox_h,
                                                            ::std::sync::Weak<dyn #service_paths>, __KITFOX_H>
                    for #struct_ident {
                        fn arc_weak_get_service_with_host(
                            this: &'__kitfox_s ::std::sync::Weak<Self>, host: &'__kitfox_h __KITFOX_H
                        ) -> ::std::sync::Weak<dyn #service_paths> {
                            this.clone() as _
                        }
                    }
                )*
            )
        }
    }

    fn get_service_with_host_member_impls<'i>(
        &self,
        comp_services: impl Iterator<Item = &'i syn::Path>,
        comp_service_members: impl Iterator<Item = &'i syn::Member>,
        comp_service_member_types: impl Iterator<Item = &'i syn::Type>,
    ) -> proc_macro2::TokenStream {
        let struct_ident: &syn::Ident = &self.struct_item.ident;
        let comp_service_member_types = comp_service_member_types;
        if cfg!(all(
            feature = "negative_impls",
            feature = "with_negative_coherence"
        )) {
            quote_spanned!(self.span => /* GetServiceWithHost is auto implemented*/)
        } else {
            quote_spanned!(self.span =>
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
        }
    }

    fn service_member_map(&self) -> syn::Result<HashMap<syn::Path, syn::Member>> {
        self.struct_item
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
                                let service_trait_paths: Services =
                                    syn::parse2(meta.tokens.clone())?;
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

    fn member_type_map(&self) -> HashMap<syn::Member, &syn::Type> {
        self.struct_item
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
            .collect()
    }

    fn service_paths(&self) -> Result<Vec<syn::Path>, syn::Error> {
        self.struct_item
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("services"))
            .try_flat_map(|attr| {
                attr.parse_args_with(Punctuated::<syn::Path, syn::Token![,]>::parse_terminated)
            })
            .collect::<Result<_, _>>()
    }
}
