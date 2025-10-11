use std::collections::HashMap;

use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote_spanned;
use syn::{
    Token,
    parse::{Parse, ParseStream},
    parse_quote_spanned,
    punctuated::Punctuated,
};

use crate::try_flatten::TryFlatMap;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum PreciseServiceImplKind {
    Ref,
    Rc,
    Arc,
}
impl Parse for PreciseServiceImplKind {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        if input.peek(Token![ref]) {
            input.parse::<Token![ref]>().unwrap();
            Ok(Self::Ref)
        } else {
            let ident = input.parse::<syn::Ident>()?;
            if ident == "rc" {
                Ok(Self::Rc)
            } else if ident == "arc" {
                Ok(Self::Arc)
            } else {
                Err(input.error("unexpected precise service impl ident"))
            }
        }
    }
}

struct Service {
    precise_marker: Option<PreciseServiceImplKind>,
    path: syn::Path,
}
impl Parse for Service {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Ok(Self {
            precise_marker: if input.fork().parse::<PreciseServiceImplKind>().is_ok() {
                Some(input.parse::<PreciseServiceImplKind>()?)
            } else {
                None
            },
            path: input.parse()?,
        })
    }
}

struct Services {
    trait_paths: Punctuated<Service, syn::Token![,]>,
}
impl Parse for Services {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Ok(Self {
            trait_paths: Punctuated::parse_terminated(input)?,
        })
    }
}

enum ServicesDecoratorArgs {
    Services(Services),
    Inherit,
}
impl Parse for ServicesDecoratorArgs {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        if input.peek(Token![*]) {
            input.parse::<Token![*]>().unwrap();
            Ok(Self::Inherit)
        } else {
            input.parse::<Services>().map(Self::Services)
        }
    }
}

#[derive(Default)]
struct ServiceMemberMap {
    precise_mappings: HashMap<PreciseServiceImplKind, HashMap<syn::Path, syn::Member>>,
    specific_mappings: HashMap<syn::Path, syn::Member>,
    inheriting_members: Vec<syn::Member>,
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

        let service_member_map = self.service_member_map()?;

        let get_service_ty_impls = self.get_service_ty_impls(&service_paths);
        let precise_get_service_member_impls =
            self.precise_get_service_member_impls(&member_type_map, &service_member_map);
        let get_service_member_impls =
            self.get_service_member_impls(&member_type_map, &service_member_map);
        let inheriting_get_service_member_impls =
            self.inheriting_get_service_member_impls(&member_type_map, &service_member_map);

        let get_service_with_host_ty_impls = self.get_service_with_host_ty_impls(&service_paths);
        let precise_get_service_with_host_member_impls =
            self.precise_get_service_with_host_member_impls(&member_type_map, &service_member_map);
        let get_service_with_host_member_impls =
            self.get_service_with_host_member_impls(&member_type_map, &service_member_map);
        let inheriting_get_service_with_host_member_impls = self
            .inheriting_get_service_with_host_member_impls(&member_type_map, &service_member_map);

        Ok(quote_spanned!(self.span =>
            #get_service_ty_impls
            #precise_get_service_member_impls
            #get_service_member_impls
            #inheriting_get_service_member_impls

            #get_service_with_host_ty_impls
            #precise_get_service_with_host_member_impls
            #get_service_with_host_member_impls
            #inheriting_get_service_with_host_member_impls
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

    fn ref_get_service_member_impls<const WHERE_MEMBER_IMPLS: bool>(
        &self,
        member_type_map: &HashMap<syn::Member, &syn::Type>,
        service_member_map: &HashMap<syn::Path, syn::Member>,
    ) -> proc_macro2::TokenStream {
        let struct_ident: &syn::Ident = &self.struct_item.ident;

        let services = service_member_map.keys();
        let service_members = service_member_map.values();
        let service_member_types = service_members
            .clone()
            .map(|member| member_type_map[member]);

        let where_clauses =
            service_member_map
                .iter()
                .map(|(service, member)| -> Option<syn::WhereClause> {
                    if WHERE_MEMBER_IMPLS {
                        let member_type = member_type_map[member];
                        Some(parse_quote_spanned!(self.span =>
                            where
                                #member_type:
                                    ::kitfox::GetServiceWithHost<
                                        '__kitfox_s, '__kitfox_s,
                                        &'__kitfox_s dyn #service, Self
                                    >
                        ))
                    } else {
                        None
                    }
                });

        quote_spanned!(self.span =>
            #(
                impl<'__kitfox_s> ::kitfox::GetService<'__kitfox_s, &'__kitfox_s dyn #services> for #struct_ident {
                    #where_clauses
                    fn get_service(&'__kitfox_s self) -> &'__kitfox_s dyn #services {
                        <#service_member_types
                        as ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, &'__kitfox_s dyn #services, Self>>
                            ::get_service_with_host(
                                &self.#service_members, self
                            )
                    }
                }
            )*
        )
    }
    fn wrapty_get_service_member_impls<const WHERE_MEMBER_IMPLS: bool>(
        &self,
        member_type_map: &HashMap<syn::Member, &syn::Type>,
        service_member_map: &HashMap<syn::Path, syn::Member>,
        service_type_wrap: &syn::Path,
    ) -> proc_macro2::TokenStream {
        let struct_ident: &syn::Ident = &self.struct_item.ident;

        let services = service_member_map.keys();
        let service_members = service_member_map.values();
        let service_member_types = service_members
            .clone()
            .map(|member| member_type_map[member]);

        let where_clauses =
            service_member_map
                .iter()
                .map(|(service, member)| -> Option<syn::WhereClause> {
                    if WHERE_MEMBER_IMPLS {
                        let member_type = member_type_map[member];
                        Some(parse_quote_spanned!(self.span =>
                            where
                                #member_type:
                                    ::kitfox::GetServiceWithHost<
                                        '__kitfox_s, '__kitfox_s,
                                        #service_type_wrap<dyn #service>, Self
                                    >
                        ))
                    } else {
                        None
                    }
                });

        quote_spanned!(self.span =>
            #(
                impl<'__kitfox_s> ::kitfox::GetService<'__kitfox_s, #service_type_wrap<dyn #services>> for #struct_ident
                    #where_clauses
                {
                    fn get_service(&'__kitfox_s self) -> #service_type_wrap<dyn #services> {
                        <#service_member_types as
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, #service_type_wrap<dyn #services>, Self>>
                            ::get_service_with_host(
                                &self.#service_members, self
                            )
                    }
                }
            )*
        )
    }

    fn precise_get_service_member_impls(
        &self,
        member_type_map: &HashMap<syn::Member, &syn::Type>,
        service_member_map: &ServiceMemberMap,
    ) -> proc_macro2::TokenStream {
        let precise_impls = service_member_map.precise_mappings.iter().map(
            |(precise_impl_kind, service_member_map)| {
                let gen_ref_impls = || {
                    self.ref_get_service_member_impls::<false>(member_type_map, service_member_map)
                };
                let gen_wrapty_impl = |wrapty| {
                    self.wrapty_get_service_member_impls::<false>(
                        member_type_map,
                        service_member_map,
                        wrapty,
                    )
                };

                match precise_impl_kind {
                    PreciseServiceImplKind::Ref => gen_ref_impls(),
                    PreciseServiceImplKind::Rc => {
                        let ref_get_service_member_impls = gen_ref_impls();
                        let rc_get_service_member_impls =
                            gen_wrapty_impl(&parse_quote_spanned!(self.span => ::std::rc::Rc));
                        quote_spanned!(self.span =>
                            #ref_get_service_member_impls
                            #rc_get_service_member_impls
                        )
                    }
                    PreciseServiceImplKind::Arc => {
                        let ref_get_service_member_impls = gen_ref_impls();
                        let rc_get_service_member_impls =
                            gen_wrapty_impl(&parse_quote_spanned!(self.span => ::std::sync::Arc));
                        quote_spanned!(self.span =>
                            #ref_get_service_member_impls
                            #rc_get_service_member_impls
                        )
                    }
                }
            },
        );

        quote_spanned!(self.span =>
            #(#precise_impls)*
        )
    }

    fn get_service_member_impls(
        &self,
        member_type_map: &HashMap<syn::Member, &syn::Type>,
        service_member_map: &ServiceMemberMap,
    ) -> proc_macro2::TokenStream {
        let struct_ident: &syn::Ident = &self.struct_item.ident;

        let services = service_member_map.specific_mappings.keys();
        let service_members = service_member_map.specific_mappings.values();
        let service_member_types = service_members
            .clone()
            .map(|member| member_type_map[member]);

        quote_spanned!(self.span =>
            #(
                impl<'__kitfox_s> ::kitfox::GetService<'__kitfox_s, &'__kitfox_s dyn #services> for #struct_ident
                    where
                        #service_member_types:
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, &'__kitfox_s dyn #services, Self>
                {
                    fn get_service(&'__kitfox_s self) -> &'__kitfox_s dyn #services {
                        <#service_member_types
                        as ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, &'__kitfox_s dyn #services, Self>>
                            ::get_service_with_host(
                                &self.#service_members, self
                            )
                    }
                }
                impl<'__kitfox_s> ::kitfox::GetService<'__kitfox_s, ::std::rc::Rc<dyn #services>> for #struct_ident
                    where
                        #service_member_types:
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Rc<dyn #services>, Self>
                {
                    fn get_service(&'__kitfox_s self) -> ::std::rc::Rc<dyn #services> {
                        <#service_member_types as
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Rc<dyn #services>, Self>>
                            ::get_service_with_host(
                                &self.#service_members, self
                            )
                    }
                }
                impl<'__kitfox_s> ::kitfox::GetService<'__kitfox_s, ::std::sync::Arc<dyn #services>> for #struct_ident
                    where
                        #service_member_types:
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Arc<dyn #services>, Self>
                {
                    fn get_service(&'__kitfox_s self) -> ::std::sync::Arc<dyn #services> {
                        <#service_member_types as
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Arc<dyn #services>, Self>>
                            ::get_service_with_host(
                                &self.#service_members, self
                            )
                    }
                }
                impl<'__kitfox_s> ::kitfox::GetService<'__kitfox_s, ::std::rc::Weak<dyn #services>> for #struct_ident
                    where
                        #service_member_types:
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Weak<dyn #services>, Self>
                {
                    fn get_service(&'__kitfox_s self) -> ::std::rc::Weak<dyn #services> {
                        <#service_member_types as
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Weak<dyn #services>, Self>>
                            ::get_service_with_host(
                                &self.#service_members, self
                            )
                    }
                }
                impl<'__kitfox_s> ::kitfox::GetService<'__kitfox_s, ::std::sync::Weak<dyn #services>> for #struct_ident
                    where
                        #service_member_types:
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Weak<dyn #services>, Self>
                {
                    fn get_service(&'__kitfox_s self) -> ::std::sync::Weak<dyn #services> {
                        <#service_member_types as
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Weak<dyn #services>, Self>>
                            ::get_service_with_host(
                                &self.#service_members, self
                            )
                    }
                }
            )*
        )
    }

    fn inheriting_get_service_member_impls(
        &self,
        member_type_map: &HashMap<syn::Member, &syn::Type>,
        service_member_map: &ServiceMemberMap,
    ) -> proc_macro2::TokenStream {
        let struct_ident: &syn::Ident = &self.struct_item.ident;
        let inheriting_members: &[syn::Member] = &service_member_map.inheriting_members[..];
        let inheriting_member_types = inheriting_members
            .iter()
            .map(|member| member_type_map[member]);

        quote_spanned!(self.span =>
            #(
                impl<'__kitfox_s, __KITFOX_S: ?Sized> ::kitfox::GetService<'__kitfox_s, &'__kitfox_s __KITFOX_S> for #struct_ident
                    where
                        #inheriting_member_types:
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, &'__kitfox_s __KITFOX_S, Self>
                {
                    fn get_service(&'__kitfox_s self) -> &'__kitfox_s __KITFOX_S {
                        <#inheriting_member_types
                        as ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, &'__kitfox_s __KITFOX_S, Self>>
                            ::get_service_with_host(
                                &self.#inheriting_members, self
                            )
                    }
                }
                impl<'__kitfox_s, __KITFOX_S: ?Sized> ::kitfox::GetService<'__kitfox_s, ::std::rc::Rc<__KITFOX_S>> for #struct_ident
                    where
                        #inheriting_member_types:
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Rc<__KITFOX_S>, Self>
                {
                    fn get_service(&'__kitfox_s self) -> ::std::rc::Rc<__KITFOX_S> {
                        <#inheriting_member_types as
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Rc<__KITFOX_S>, Self>>
                            ::get_service_with_host(
                                &self.#inheriting_members, self
                            )
                    }
                }
                impl<'__kitfox_s, __KITFOX_S: ?Sized> ::kitfox::GetService<'__kitfox_s, ::std::sync::Arc<__KITFOX_S>> for #struct_ident
                    where
                        #inheriting_member_types:
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Arc<__KITFOX_S>, Self>
                {
                    fn get_service(&'__kitfox_s self) -> ::std::sync::Arc<__KITFOX_S> {
                        <#inheriting_member_types as
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Arc<__KITFOX_S>, Self>>
                            ::get_service_with_host(
                                &self.#inheriting_members, self
                            )
                    }
                }
                impl<'__kitfox_s, __KITFOX_S: ?Sized> ::kitfox::GetService<'__kitfox_s, ::std::rc::Weak<__KITFOX_S>> for #struct_ident
                    where
                        #inheriting_member_types:
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Weak<__KITFOX_S>, Self>
                {
                    fn get_service(&'__kitfox_s self) -> ::std::rc::Weak<__KITFOX_S> {
                        <#inheriting_member_types as
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Weak<__KITFOX_S>, Self>>
                            ::get_service_with_host(
                                &self.#inheriting_members, self
                            )
                    }
                }
                impl<'__kitfox_s, __KITFOX_S: ?Sized> ::kitfox::GetService<'__kitfox_s, ::std::sync::Weak<__KITFOX_S>> for #struct_ident
                    where
                        #inheriting_member_types:
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Weak<__KITFOX_S>, Self>
                {
                    fn get_service(&'__kitfox_s self) -> ::std::sync::Weak<__KITFOX_S> {
                        <#inheriting_member_types as
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Weak<__KITFOX_S>, Self>>
                            ::get_service_with_host(
                                &self.#inheriting_members, self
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

    fn ref_get_service_with_host_member_impls<const WHERE_MEMBER_IMPLS: bool>(
        &self,
        member_type_map: &HashMap<syn::Member, &syn::Type>,
        service_member_map: &HashMap<syn::Path, syn::Member>,
    ) -> proc_macro2::TokenStream {
        let struct_ident: &syn::Ident = &self.struct_item.ident;

        let services = service_member_map.keys();
        let service_members = service_member_map.values();
        let service_member_types = service_members
            .clone()
            .map(|member| member_type_map[member]);

        let where_clauses =
            service_member_map
                .iter()
                .map(|(service, member)| -> Option<syn::WhereClause> {
                    if WHERE_MEMBER_IMPLS {
                        let member_type = member_type_map[member];
                        Some(parse_quote_spanned!(self.span =>
                            where
                                #member_type:
                                    ::kitfox::GetServiceWithHost<
                                        '__kitfox_s, '__kitfox_s,
                                        &'__kitfox_s dyn #service, Self
                                    >
                        ))
                    } else {
                        None
                    }
                });

        quote_spanned!(self.span =>
            #(
                impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                    ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_h, &'__kitfox_s dyn #services, __KITFOX_H>
                for #struct_ident
                    #where_clauses
                {
                    fn get_service_with_host(&'__kitfox_s self, _host: &'__kitfox_h __KITFOX_H) -> &'__kitfox_s dyn #services {
                        <#service_member_types
                        as ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, &'__kitfox_s dyn #services, Self>>
                            ::get_service_with_host(
                                &self.#service_members, self
                            )
                    }
                }
            )*
        )
    }
    fn wrapty_get_service_with_host_member_impls<const WHERE_MEMBER_IMPLS: bool>(
        &self,
        member_type_map: &HashMap<syn::Member, &syn::Type>,
        service_member_map: &HashMap<syn::Path, syn::Member>,
        service_type_wrap: &syn::Path,
    ) -> proc_macro2::TokenStream {
        let struct_ident: &syn::Ident = &self.struct_item.ident;

        let services = service_member_map.keys();
        let service_members = service_member_map.values();
        let service_member_types = service_members
            .clone()
            .map(|member| member_type_map[member]);

        let where_clauses =
            service_member_map
                .iter()
                .map(|(service, member)| -> Option<syn::WhereClause> {
                    if WHERE_MEMBER_IMPLS {
                        let member_type = member_type_map[member];
                        Some(parse_quote_spanned!(self.span =>
                            where
                                #member_type:
                                    ::kitfox::GetServiceWithHost<
                                        '__kitfox_s, '__kitfox_s,
                                        #service_type_wrap<dyn #service>, Self
                                    >
                        ))
                    } else {
                        None
                    }
                });

        quote_spanned!(self.span =>
            #(
                impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                    ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_h, #service_type_wrap<dyn #services>, __KITFOX_H>
                for #struct_ident
                    #where_clauses
                {
                    fn get_service_with_host(&'__kitfox_s self, _host: &'__kitfox_h __KITFOX_H) -> #service_type_wrap<dyn #services> {
                        <#service_member_types as
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, #service_type_wrap<dyn #services>, Self>>
                            ::get_service_with_host(
                                &self.#service_members, self
                            )
                    }
                }
            )*
        )
    }

    fn precise_get_service_with_host_member_impls(
        &self,
        member_type_map: &HashMap<syn::Member, &syn::Type>,
        service_member_map: &ServiceMemberMap,
    ) -> proc_macro2::TokenStream {
        if cfg!(all(
            feature = "negative_impls",
            feature = "with_negative_coherence"
        )) {
            quote_spanned!(self.span => /* GetServiceWithHost is auto implemented*/)
        } else {
            let precise_impls = service_member_map.precise_mappings.iter().map(
                |(precise_impl_kind, service_member_map)| {
                    let gen_ref_impls = || {
                        self.ref_get_service_with_host_member_impls::<false>(
                            member_type_map,
                            service_member_map,
                        )
                    };
                    let gen_wrapty_impl = |wrapty| {
                        self.wrapty_get_service_with_host_member_impls::<false>(
                            member_type_map,
                            service_member_map,
                            wrapty,
                        )
                    };

                    match precise_impl_kind {
                        PreciseServiceImplKind::Ref => gen_ref_impls(),
                        PreciseServiceImplKind::Rc => {
                            let ref_impls = gen_ref_impls();
                            let rc_impls =
                                gen_wrapty_impl(&parse_quote_spanned!(self.span => ::std::rc::Rc));
                            quote_spanned!(self.span =>
                                #ref_impls
                                #rc_impls
                            )
                        }
                        PreciseServiceImplKind::Arc => {
                            let ref_impls = gen_ref_impls();
                            let arc_impls = gen_wrapty_impl(
                                &parse_quote_spanned!(self.span => ::std::sync::Arc),
                            );
                            quote_spanned!(self.span =>
                                #ref_impls
                                #arc_impls
                            )
                        }
                    }
                },
            );

            quote_spanned!(self.span =>
                #(#precise_impls)*
            )
        }
    }

    fn get_service_with_host_member_impls(
        &self,
        member_type_map: &HashMap<syn::Member, &syn::Type>,
        service_member_map: &ServiceMemberMap,
    ) -> proc_macro2::TokenStream {
        let struct_ident: &syn::Ident = &self.struct_item.ident;

        let services = service_member_map.specific_mappings.keys();
        let service_members = service_member_map.specific_mappings.values();
        let service_member_types = service_members
            .clone()
            .map(|member| member_type_map[member]);

        if cfg!(all(
            feature = "negative_impls",
            feature = "with_negative_coherence"
        )) {
            quote_spanned!(self.span => /* GetServiceWithHost is auto implemented*/)
        } else {
            quote_spanned!(self.span =>
                #(
                    impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_h, &'__kitfox_s dyn #services, __KITFOX_H>
                    for #struct_ident
                        where
                            #service_member_types:
                                ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, &'__kitfox_s dyn #services, Self>
                    {
                        fn get_service_with_host(&'__kitfox_s self, _host: &'__kitfox_h __KITFOX_H) -> &'__kitfox_s dyn #services {
                            <#service_member_types
                            as ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, &'__kitfox_s dyn #services, Self>>
                                ::get_service_with_host(
                                    &self.#service_members, self
                                )
                        }
                    }
                    impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_h, ::std::rc::Rc<dyn #services>, __KITFOX_H>
                    for #struct_ident
                        where
                            #service_member_types:
                                ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Rc<dyn #services>, Self>
                    {
                        fn get_service_with_host(&'__kitfox_s self, _host: &'__kitfox_h __KITFOX_H) -> ::std::rc::Rc<dyn #services> {
                            <#service_member_types as
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Rc<dyn #services>, Self>>
                                ::get_service_with_host(
                                    &self.#service_members, self
                                )
                        }
                    }
                    impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_h, ::std::sync::Arc<dyn #services>, __KITFOX_H>
                    for #struct_ident
                        where
                            #service_member_types:
                                ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Arc<dyn #services>, Self>
                    {
                        fn get_service_with_host(&'__kitfox_s self, _host: &'__kitfox_h __KITFOX_H) -> ::std::sync::Arc<dyn #services> {
                            <#service_member_types as
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Arc<dyn #services>, Self>>
                                ::get_service_with_host(
                                    &self.#service_members, self
                                )
                        }
                    }
                    impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_h, ::std::rc::Weak<dyn #services>, __KITFOX_H>
                    for #struct_ident
                        where
                            #service_member_types:
                                ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Weak<dyn #services>, Self>
                    {
                        fn get_service_with_host(&'__kitfox_s self, _host: &'__kitfox_h __KITFOX_H) -> ::std::rc::Weak<dyn #services> {
                            <#service_member_types as
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Weak<dyn #services>, Self>>
                                ::get_service_with_host(
                                    &self.#service_members, self
                                )
                        }
                    }
                    impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_h, ::std::sync::Weak<dyn #services>, __KITFOX_H>
                    for #struct_ident
                        where
                            #service_member_types:
                                ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Weak<dyn #services>, Self>
                    {
                        fn get_service_with_host(&'__kitfox_s self, _host: &'__kitfox_h __KITFOX_H) -> ::std::sync::Weak<dyn #services> {
                            <#service_member_types as
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Weak<dyn #services>, Self>>
                                ::get_service_with_host(
                                    &self.#service_members, self
                                )
                        }
                    }
                )*
            )
        }
    }

    fn inheriting_get_service_with_host_member_impls(
        &self,
        member_type_map: &HashMap<syn::Member, &syn::Type>,
        service_member_map: &ServiceMemberMap,
    ) -> proc_macro2::TokenStream {
        let struct_ident: &syn::Ident = &self.struct_item.ident;
        let inheriting_members: &[syn::Member] = &service_member_map.inheriting_members[..];
        let inheriting_member_types = inheriting_members
            .iter()
            .map(|member| member_type_map[member]);

        quote_spanned!(self.span =>
            #(
                impl<'__kitfox_s, '__kitfox_h, __KITFOX_S: ?Sized, __KITFOX_H: ?Sized>
                    ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_h, &'__kitfox_s __KITFOX_S, __KITFOX_H>
                for #struct_ident
                    where
                        #inheriting_member_types:
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, &'__kitfox_s __KITFOX_S, Self>
                {
                    fn get_service_with_host(&'__kitfox_s self, _host: &'__kitfox_h __KITFOX_H) -> &'__kitfox_s __KITFOX_S {
                        <#inheriting_member_types
                        as ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, &'__kitfox_s __KITFOX_S, Self>>
                            ::get_service_with_host(
                                &self.#inheriting_members, self
                            )
                    }
                }
                impl<'__kitfox_s, '__kitfox_h, __KITFOX_S: ?Sized, __KITFOX_H: ?Sized>
                    ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_h, ::std::rc::Rc<__KITFOX_S>, __KITFOX_H>
                for #struct_ident
                    where
                        #inheriting_member_types:
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Rc<__KITFOX_S>, Self>
                {
                    fn get_service_with_host(&'__kitfox_s self, _host: &'__kitfox_h __KITFOX_H) -> ::std::rc::Rc<__KITFOX_S> {
                        <#inheriting_member_types as
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Rc<__KITFOX_S>, Self>>
                            ::get_service_with_host(
                                &self.#inheriting_members, self
                            )
                    }
                }
                impl<'__kitfox_s, '__kitfox_h, __KITFOX_S: ?Sized, __KITFOX_H: ?Sized>
                    ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_h, ::std::sync::Arc<__KITFOX_S>, __KITFOX_H>
                for #struct_ident
                    where
                        #inheriting_member_types:
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Arc<__KITFOX_S>, Self>
                {
                    fn get_service_with_host(&'__kitfox_s self, _host: &'__kitfox_h __KITFOX_H) -> ::std::sync::Arc<__KITFOX_S> {
                        <#inheriting_member_types as
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Arc<__KITFOX_S>, Self>>
                            ::get_service_with_host(
                                &self.#inheriting_members, self
                            )
                    }
                }
                impl<'__kitfox_s, '__kitfox_h, __KITFOX_S: ?Sized, __KITFOX_H: ?Sized>
                    ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_h, ::std::rc::Weak<__KITFOX_S>, __KITFOX_H>
                for #struct_ident
                    where
                        #inheriting_member_types:
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Weak<__KITFOX_S>, Self>
                {
                    fn get_service_with_host(&'__kitfox_s self, _host: &'__kitfox_h __KITFOX_H) -> ::std::rc::Weak<__KITFOX_S> {
                        <#inheriting_member_types as
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::rc::Weak<__KITFOX_S>, Self>>
                            ::get_service_with_host(
                                &self.#inheriting_members, self
                            )
                    }
                }
                impl<'__kitfox_s, '__kitfox_h, __KITFOX_S: ?Sized, __KITFOX_H: ?Sized>
                    ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_h, ::std::sync::Weak<__KITFOX_S>, __KITFOX_H>
                for #struct_ident
                    where
                        #inheriting_member_types:
                            ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Weak<__KITFOX_S>, Self>
                {
                    fn get_service_with_host(&'__kitfox_s self, _host: &'__kitfox_h __KITFOX_H) -> ::std::sync::Weak<__KITFOX_S> {
                        <#inheriting_member_types as
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_s, ::std::sync::Weak<__KITFOX_S>, Self>>
                            ::get_service_with_host(
                                &self.#inheriting_members, self
                            )
                    }
                }
            )*
        )
    }

    fn service_member_map(&self) -> syn::Result<ServiceMemberMap> {
        let mut smm = ServiceMemberMap::default();
        for (field_idx, field) in self.struct_item.fields.iter().enumerate() {
            let member = field
                .ident
                .clone()
                .map_or(syn::Member::Unnamed(field_idx.into()), syn::Member::Named);
            for attr in &field.attrs {
                if let syn::Meta::List(meta) = &attr.meta
                    && meta.path.is_ident("services")
                {
                    match syn::parse2::<ServicesDecoratorArgs>(meta.tokens.clone())? {
                        ServicesDecoratorArgs::Services(services) => {
                            for service in services.trait_paths {
                                if let Some(precise_marker) = service.precise_marker {
                                    smm.precise_mappings
                                        .entry(precise_marker)
                                        .or_default()
                                        .insert(service.path, member.clone());
                                } else {
                                    smm.specific_mappings.insert(service.path, member.clone());
                                }
                            }
                        }
                        ServicesDecoratorArgs::Inherit => {
                            smm.inheriting_members.push(member.clone());
                        }
                    }
                }
            }
        }
        Ok(smm)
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
