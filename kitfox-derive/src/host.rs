use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote_spanned;
use syn::parse_quote_spanned;

use crate::service_member_map::{PreciseServiceImplKind, Services};

pub(crate) fn host_impl(args: TokenStream, token_stream: TokenStream) -> TokenStream {
    let span = Span::mixed_site();

    let services = syn::parse_macro_input!(args as Services);

    let mut trait_item = syn::parse_macro_input!(token_stream as syn::ItemTrait);
    let trait_ident = &trait_item.ident;

    let mut impls = vec![];

    for service in services.trait_paths {
        let service_path = service.path;
        let get_service_ref = parse_quote_spanned!(span =>
            for<'__kitfox_s> ::kitfox::GetService<'__kitfox_s, &'__kitfox_s dyn #service_path>
        );
        let get_service_with_host_ref_impl = quote_spanned!(span =>
            impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_h, &'__kitfox_s dyn #service_path, __KITFOX_H>
                for dyn #trait_ident
            {
                fn get_service_with_host(&'__kitfox_s self, _host: &'__kitfox_h __KITFOX_H) -> &'__kitfox_s dyn #service_path {
                    self.get_service()
                }
            }
        );
        match service.precise_marker {
            Some(PreciseServiceImplKind::Arc) => {
                trait_item.supertraits.push(get_service_ref);
                trait_item.supertraits.push(
                    parse_quote_spanned!(span =>
                        for<'__kitfox_s> ::kitfox::GetService<'__kitfox_s, ::std::sync::Arc<dyn #service_path>>
                    ),
                );
                impls.push(get_service_with_host_ref_impl);
                impls.push(quote_spanned!(span =>
                    impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_h, ::std::sync::Arc<dyn #service_path>, __KITFOX_H>
                        for dyn #trait_ident
                    {
                        fn get_service_with_host(&'__kitfox_s self, _host: &'__kitfox_h __KITFOX_H) -> ::std::sync::Arc<dyn #service_path> {
                            self.get_service()
                        }
                    }
                ));
            }
            Some(PreciseServiceImplKind::Rc) => {
                trait_item.supertraits.push(get_service_ref);
                trait_item.supertraits.push(
                    parse_quote_spanned!(span =>
                        for<'__kitfox_s> ::kitfox::GetService<'__kitfox_s, ::std::rc::Rc<dyn #service_path>>
                    ),
                );
                impls.push(get_service_with_host_ref_impl);
                impls.push(quote_spanned!(span =>
                    impl<'__kitfox_s, '__kitfox_h, __KITFOX_H: ?Sized>
                        ::kitfox::GetServiceWithHost<'__kitfox_s, '__kitfox_h, ::std::rc::Rc<dyn #service_path>, __KITFOX_H>
                        for dyn #trait_ident
                    {
                        fn get_service_with_host(&'__kitfox_s self, _host: &'__kitfox_h __KITFOX_H) -> ::std::rc::Rc<dyn #service_path> {
                            self.get_service()
                        }
                    }
                ));
            }
            Some(PreciseServiceImplKind::Ref) | None => {
                trait_item.supertraits.push(get_service_ref);
                impls.push(get_service_with_host_ref_impl);
            }
        }
    }

    quote_spanned!(span =>
        #trait_item
        #(#impls)*
    )
    .into()
}
