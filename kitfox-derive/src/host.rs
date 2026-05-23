use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote_spanned;
use syn::parse_quote_spanned;

use crate::service_member_map::{PreciseServiceImplKind, Services};

pub(crate) fn host_impl(args: TokenStream, token_stream: TokenStream) -> TokenStream {
    let span = Span::mixed_site();

    let services = syn::parse_macro_input!(args as Services);

    let mut trait_item = syn::parse_macro_input!(token_stream as syn::ItemTrait);

    for service in services.trait_paths {
        let service_path = service.path;
        let get_service_ref = parse_quote_spanned!(span =>
            for<'__kitfox_s> ::kitfox::GetService<'__kitfox_s, &'__kitfox_s dyn #service_path>
        );
        match service.precise_marker {
            Some(PreciseServiceImplKind::Arc) => {
                trait_item.supertraits.push(get_service_ref);
                trait_item.supertraits.push(
                    parse_quote_spanned!(span =>
                        for<'__kitfox_s> ::kitfox::GetService<'__kitfox_s, ::std::sync::Arc<dyn #service_path>>
                    ),
                );
                trait_item.supertraits.push(
                    parse_quote_spanned!(span =>
                        for<'__kitfox_s> ::kitfox::GetService<'__kitfox_s, ::std::sync::Weak<dyn #service_path>>
                    ),
                );
            }
            Some(PreciseServiceImplKind::Rc) => {
                trait_item.supertraits.push(get_service_ref);
                trait_item.supertraits.push(
                    parse_quote_spanned!(span =>
                        for<'__kitfox_s> ::kitfox::GetService<'__kitfox_s, ::std::rc::Rc<dyn #service_path>>
                    ),
                );
                trait_item.supertraits.push(
                    parse_quote_spanned!(span =>
                        for<'__kitfox_s> ::kitfox::GetService<'__kitfox_s, ::std::rc::Weak<dyn #service_path>>
                    ),
                );
            }
            Some(PreciseServiceImplKind::Ref) | None => {
                trait_item.supertraits.push(get_service_ref);
            }
        }
    }

    quote_spanned!(span =>
        #trait_item
    )
    .into()
}
