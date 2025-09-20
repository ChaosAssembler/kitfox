use std::borrow::Cow;

use proc_macro2::Span;
use quote::quote_spanned;
use syn::parse_quote_spanned;

use crate::field_to_member;

struct Field<'f> {
    syn_field: &'f syn::Field,
    member: syn::Member,
    deferred_init: bool,
}

pub(super) struct DeriveBuildHostContext<'a> {
    span: Span,
    struct_item: &'a syn::ItemStruct,
}

impl<'a> DeriveBuildHostContext<'a> {
    pub(super) fn new(span: Span, struct_item: &'a syn::ItemStruct) -> Self {
        DeriveBuildHostContext { span, struct_item }
    }

    fn fields(&self) -> impl Iterator<Item = Field<'a>> {
        self.struct_item
            .fields
            .iter()
            .enumerate()
            .map(|(field_idx, syn_field)| Field {
                syn_field,
                member: field_to_member(field_idx, syn_field),
                deferred_init: syn_field
                    .attrs
                    .iter()
                    .any(|attr| attr.path().is_ident("deferred")),
            })
    }
    fn struct_services_attrs(&self) -> impl Iterator<Item = &'a syn::Attribute> {
        self.struct_item
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("services"))
    }
    fn field_services_attrs(&self) -> impl Iterator<Item = Vec<&syn::Attribute>> {
        self.struct_item.fields.iter().map(|field| {
            field
                .attrs
                .iter()
                .filter(|attr| attr.path().is_ident("services"))
                .collect::<Vec<_>>()
        })
    }
    fn build_host_field_types(&self) -> impl Iterator<Item = Cow<'a, syn::Type>> {
        self.fields().map(move |field| {
            if field.deferred_init {
                let field_type = &field.syn_field.ty;
                Cow::Owned(parse_quote_spanned!(self.span => ::kitfox::OptInitDefault<#field_type>))
            } else {
                Cow::Borrowed(&field.syn_field.ty)
            }
        })
    }

    fn gen_build_member_init_stmts(&self) -> impl Iterator<Item = syn::Stmt> {
        self.fields().map(move |field| -> syn::Stmt {
            let member = &field.member;
            let field_ty = &field.syn_field.ty;
            if field.deferred_init {
                parse_quote_spanned!(self.span =>
                    build_host.#member = ::std::cell::OnceCell::from(::kitfox::OptInitDefault::Init(
                        build_host
                            .#member
                            .take()
                            .map(|opt_init| opt_init.unwrap_or_init(&build_host))
                            .unwrap_or_else(|| {
                                <#field_ty as ::kitfox::NewWithHost<BuildHost>>::new_with_host(&build_host)
                            }),
                    ));
                )
            } else {
                parse_quote_spanned!(self.span =>
                    build_host.#member
                        .get_or_init(|| {
                            <#field_ty as ::kitfox::NewWithHost<BuildHost>>::new_with_host(&build_host)
                        });
                )
            }
        })
    }
    fn gen_build_member_unwrap_unchecked_stmts(
        &self,
    ) -> impl std::iter::Iterator<Item = syn::Expr> {
        self.fields().map(move |field| -> syn::Expr {
            let member = &field.member;
            if field.deferred_init {
                parse_quote_spanned!(self.span =>
                    unsafe{
                        build_host.#member
                            .into_inner().unwrap_unchecked()
                            .init().unwrap_unchecked()
                    }
                )
            } else {
                parse_quote_spanned!(self.span =>
                    unsafe { build_host.#member.into_inner().unwrap_unchecked() }
                )
            }
        })
    }

    fn gen_self_host_expr(&self) -> syn::Expr {
        let build_member_unwrap_unchecked = self.gen_build_member_unwrap_unchecked_stmts();
        match &self.struct_item.fields {
            syn::Fields::Named(fields) => {
                let field_idents = fields
                    .named
                    .iter()
                    .map(|field| field.ident.as_ref().unwrap());
                let field_idents_clone = field_idents.clone();
                parse_quote_spanned!(self.span =>
                    Self {
                        #(#field_idents_clone: #build_member_unwrap_unchecked,)*
                    }
                )
            }
            syn::Fields::Unnamed(_) => {
                parse_quote_spanned!(self.span =>
                    Self(#(#build_member_unwrap_unchecked),*)
                )
            }
            syn::Fields::Unit => parse_quote_spanned!(self.span => Self),
        }
    }
    fn gen_ref_counted_self_host_expr(&self) -> syn::Expr {
        let self_host_expr: &syn::Expr = &self.gen_self_host_expr();
        match &self.struct_item.fields {
            syn::Fields::Named(_) => {
                parse_quote_spanned!(self.span =>
                    build_host.__kitfox_host.initialize(#self_host_expr)
                )
            }
            syn::Fields::Unnamed(fields) => {
                let host_field_idx = fields.unnamed.len();
                parse_quote_spanned!(self.span =>
                    build_host.#host_field_idx.initialize(#self_host_expr)
                )
            }
            syn::Fields::Unit => {
                parse_quote_spanned!(self.span =>
                    build_host.0.initialize(#self_host_expr)
                )
            }
        }
    }

    fn gen_build_host_struct(&self, pre_rfcnt_typath: Option<syn::Path>) -> syn::ItemStruct {
        let struct_ident = &self.struct_item.ident;
        let field_services_attrs = self.field_services_attrs();
        let build_host_field_types = self.build_host_field_types();
        let struct_services_attrs = self.struct_services_attrs();
        match &self.struct_item.fields {
            syn::Fields::Named(fields) => {
                let field_idents = fields
                    .named
                    .iter()
                    .map(|field| field.ident.as_ref().unwrap());

                let host_placeholder = match pre_rfcnt_typath {
                    Some(pre_rfcnt_typath) => {
                        quote_spanned!(self.span =>
                            #(#struct_services_attrs)*
                            __kitfox_host: #pre_rfcnt_typath<#struct_ident>,
                        )
                    }
                    None => quote_spanned!(self.span =>),
                };

                parse_quote_spanned!(self.span =>
                    struct BuildHost {
                        #host_placeholder
                        #(
                            #(#field_services_attrs)*
                            #field_idents: ::std::cell::OnceCell<#build_host_field_types>,
                        )*
                    }
                )
            }
            syn::Fields::Unnamed(_) => {
                let host_placeholder = match pre_rfcnt_typath {
                    Some(pre_rfcnt_typath) => {
                        quote_spanned!(self.span =>
                            #(#struct_services_attrs)*
                            #pre_rfcnt_typath<#struct_ident>,
                        )
                    }
                    None => quote_spanned!(self.span =>),
                };
                parse_quote_spanned!(self.span =>
                    struct BuildHost(
                        #(
                            #(#field_services_attrs)*
                            ::std::cell::OnceCell<#build_host_field_types>,
                        )*
                        #host_placeholder
                    );
                )
            }
            syn::Fields::Unit => match pre_rfcnt_typath {
                Some(pre_rfcnt_typath) => {
                    parse_quote_spanned!(self.span =>
                        struct BuildHost(
                            #(#struct_services_attrs)*
                            #pre_rfcnt_typath<#struct_ident>,
                        );
                    )
                }
                None => parse_quote_spanned!(self.span =>
                    struct BuildHost;
                ),
            },
        }
    }

    pub(super) fn gen_default_impl(&self) -> syn::Item {
        let struct_ident: &syn::Ident = &self.struct_item.ident;
        let build_host_struct_item = self.gen_build_host_struct(None);
        let build_member_init_stmts = self.gen_build_member_init_stmts();
        let self_host_expr = self.gen_self_host_expr();
        let default_impl: syn::Item = parse_quote_spanned!(self.span =>
            impl ::std::default::Default for #struct_ident {
                fn default() -> Self {
                    #[derive(::std::default::Default, ::kitfox::GetService)]
                    #build_host_struct_item

                    let mut build_host = BuildHost::default();

                    #(#build_member_init_stmts)*

                    #self_host_expr
                }
            }
        );
        default_impl
    }
    pub(super) fn gen_default_rc_impl(&self) -> syn::Item {
        let struct_ident: &syn::Ident = &self.struct_item.ident;
        let rc_build_host_struct_item =
            self.gen_build_host_struct(Some(parse_quote_spanned!(self.span =>::kitfox::PreRc)));
        let build_member_init_stmts = self.gen_build_member_init_stmts();
        let rfcnt_self_host_expr = self.gen_ref_counted_self_host_expr();
        let default_arc_impl: syn::Item = parse_quote_spanned!(self.span =>
            impl ::kitfox::HostDefaultRc for #struct_ident {
                fn default_rc() -> ::std::rc::Rc<Self> {
                    #[derive(::std::default::Default, ::kitfox::GetService)]
                    #rc_build_host_struct_item

                    let mut build_host = BuildHost::default();

                    #(#build_member_init_stmts)*

                    #rfcnt_self_host_expr
                }
            }
        );
        default_arc_impl
    }
    pub(super) fn gen_default_arc_impl(&self) -> syn::Item {
        let struct_ident: &syn::Ident = &self.struct_item.ident;
        let arc_build_host_struct_item =
            self.gen_build_host_struct(Some(parse_quote_spanned!(self.span =>::kitfox::PreArc)));
        let build_member_init_stmts = self.gen_build_member_init_stmts();
        let rfcnt_self_host_expr = self.gen_ref_counted_self_host_expr();
        let default_arc_impl: syn::Item = parse_quote_spanned!(self.span =>
            impl ::kitfox::HostDefaultArc for #struct_ident {
                fn default_arc() -> ::std::sync::Arc<Self> {
                    #[derive(::std::default::Default, ::kitfox::GetService)]
                    #arc_build_host_struct_item

                    let mut build_host = BuildHost::default();

                    #(#build_member_init_stmts)*

                    #rfcnt_self_host_expr
                }
            }
        );
        default_arc_impl
    }
}
