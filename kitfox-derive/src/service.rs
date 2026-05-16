use proc_macro::TokenStream;

use proc_macro2::Span;
use quote::quote_spanned;

pub(crate) fn service_impl(args: TokenStream, token_stream: TokenStream) -> TokenStream {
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

            impl<'s, 'h, S, H: ?Sized> GetServiceWithHost<'s, 'h, S, H> for dyn #trait_ident
            where
                Self: GetService<'s, S>,
            {
                fn get_service_with_host(&'s self, _host: &'h H) -> S {
                    self.get_service()
                }
            }
            impl<'s, 'h, S, H: ?Sized> RcGetServiceWithHost<'s, 'h, S, H> for dyn #trait_ident
            where
                Rc<Self>: GetService<'s, S>,
            {
                fn rc_get_service_with_host(self: &'s Rc<Self>, _host: &'h H) -> S {
                    self.get_service()
                }
            }
            impl<'s, 'h, S, H: ?Sized> ArcGetServiceWithHost<'s, 'h, S, H> for dyn #trait_ident
            where
                Arc<Self>: GetService<'s, S>,
            {
                fn arc_get_service_with_host(self: &'s Arc<Self>, _host: &'h H) -> S {
                    self.get_service()
                }
            }
            impl<'s, 'h, S, H: ?Sized> RcWeakGetServiceWithHost<'s, 'h, S, H> for dyn #trait_ident
            where
                rc::Weak<Self>: GetService<'s, S>,
            {
                fn rc_weak_get_service_with_host(this: &'s rc::Weak<Self>, _host: &'h H) -> S {
                    this.get_service()
                }
            }
            impl<'s, 'h, S, H: ?Sized> ArcWeakGetServiceWithHost<'s, 'h, S, H> for dyn #trait_ident
            where
                sync::Weak<Self>: GetService<'s, S>,
            {
                fn arc_weak_get_service_with_host(this: &'s sync::Weak<Self>, _host: &'h H) -> S {
                    this.get_service()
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
