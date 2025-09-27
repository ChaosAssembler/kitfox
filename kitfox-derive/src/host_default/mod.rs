use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::quote_spanned;
use syn::parse_macro_input;

mod context;

pub(super) fn derive_host_default_impl(token_stream: TokenStream) -> TokenStream {
    let span = Span::mixed_site();
    let struct_item = parse_macro_input!(token_stream as syn::ItemStruct);
    let derive_ctx = context::DeriveBuildHostContext::new(span, &struct_item);

    let default_impl = derive_ctx.gen_default_impl();

    quote_spanned!(span =>
        #default_impl
    )
    .into()
}

pub(super) fn derive_host_default_rc_impl(token_stream: TokenStream) -> TokenStream {
    let span = Span::mixed_site();
    let struct_item = parse_macro_input!(token_stream as syn::ItemStruct);
    let derive_ctx = context::DeriveBuildHostContext::new(span, &struct_item);

    let default_rc_impl = derive_ctx.gen_default_rc_impl();

    quote_spanned!(span =>
        #default_rc_impl
    )
    .into()
}

pub(super) fn derive_host_default_arc_impl(token_stream: TokenStream) -> TokenStream {
    let span = Span::mixed_site();
    let struct_item = parse_macro_input!(token_stream as syn::ItemStruct);
    let derive_ctx = context::DeriveBuildHostContext::new(span, &struct_item);

    let default_arc_impl = derive_ctx.gen_default_arc_impl();

    quote_spanned!(span =>
        #default_arc_impl
    )
    .into()
}
