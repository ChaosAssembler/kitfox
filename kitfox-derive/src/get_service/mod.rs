use context::DeriveGetServiceContext;
use proc_macro::TokenStream;
use proc_macro2::Span;

mod context;

pub(crate) fn derive_get_service_impl(token_stream: TokenStream) -> TokenStream {
    let span = Span::mixed_site();

    let struct_item = syn::parse_macro_input!(token_stream as syn::ItemStruct);

    proc_try!(DeriveGetServiceContext::new(span, &struct_item).run())
}
