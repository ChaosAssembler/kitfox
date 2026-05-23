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

            impl<'__kitfox_s, '__kitfox_h, __KITFOX_S, __KITFOX_H: ?Sized> ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_h, __KITFOX_S, __KITFOX_H> for dyn #trait_ident
            where
                Self: ::kitfox::GetService<'__kitfox_s, __KITFOX_S>,
            {
                fn get_service_with_host(&'__kitfox_s self, _host: &'__kitfox_h __KITFOX_H) -> __KITFOX_S {
                    ::kitfox::GetService::<'__kitfox_s, __KITFOX_S>::get_service(self)
                }
            }
            impl<'__kitfox_s, '__kitfox_h, __KITFOX_S, __KITFOX_H: ?Sized> ::kitfox::RcGetServiceWithHost<'__kitfox_s, '__kitfox_h, __KITFOX_S, __KITFOX_H> for dyn #trait_ident
            where
                Self: ::kitfox::RcGetService<'__kitfox_s, __KITFOX_S>,
            {
                fn rc_get_service_with_host(self: &'__kitfox_s ::std::rc::Rc<Self>, _host: &'__kitfox_h __KITFOX_H) -> __KITFOX_S {
                    ::kitfox::GetService::<'__kitfox_s, __KITFOX_S>::get_service(self)
                }
            }
            impl<'__kitfox_s, '__kitfox_h, __KITFOX_S, __KITFOX_H: ?Sized> ::kitfox::ArcGetServiceWithHost<'__kitfox_s, '__kitfox_h, __KITFOX_S, __KITFOX_H> for dyn #trait_ident
            where
                Self: ::kitfox::ArcGetService<'__kitfox_s, __KITFOX_S>,
            {
                fn arc_get_service_with_host(self: &'__kitfox_s ::std::sync::Arc<Self>, _host: &'__kitfox_h __KITFOX_H) -> __KITFOX_S {
                    ::kitfox::GetService::<'__kitfox_s, __KITFOX_S>::get_service(self)
                }
            }
            impl<'__kitfox_s, '__kitfox_h, __KITFOX_S, __KITFOX_H: ?Sized> ::kitfox::RcWeakGetServiceWithHost<'__kitfox_s, '__kitfox_h, __KITFOX_S, __KITFOX_H> for dyn #trait_ident
            where
                ::std::rc::Weak<Self>: ::kitfox::GetService<'__kitfox_s, __KITFOX_S>,
            {
                fn rc_weak_get_service_with_host(this: &'__kitfox_s ::std::rc::Weak<Self>, _host: &'__kitfox_h __KITFOX_H) -> __KITFOX_S {
                    ::kitfox::GetService::<'__kitfox_s, __KITFOX_S>::get_service(this)
                }
            }
            impl<'__kitfox_s, '__kitfox_h, __KITFOX_S, __KITFOX_H: ?Sized> ::kitfox::ArcWeakGetServiceWithHost<'__kitfox_s, '__kitfox_h, __KITFOX_S, __KITFOX_H> for dyn #trait_ident
            where
                ::std::sync::Weak<Self>: ::kitfox::GetService<'__kitfox_s, __KITFOX_S>,
            {
                fn arc_weak_get_service_with_host(this: &'__kitfox_s ::std::sync::Weak<Self>, _host: &'__kitfox_h __KITFOX_H) -> __KITFOX_S {
                    ::kitfox::GetService::<'__kitfox_s, __KITFOX_S>::get_service(this)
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
