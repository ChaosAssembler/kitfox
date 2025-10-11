use std::collections::HashMap;

use syn::{
    Token,
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum PreciseServiceImplKind {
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

pub(crate) struct Service {
    pub(crate) precise_marker: Option<PreciseServiceImplKind>,
    pub(crate) path: syn::Path,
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

pub(crate) struct Services {
    pub(crate) trait_paths: Punctuated<Service, syn::Token![,]>,
}

impl Parse for Services {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        Ok(Self {
            trait_paths: Punctuated::parse_terminated(input)?,
        })
    }
}

pub(crate) enum ServicesDecoratorArgs {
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
pub(crate) struct ServiceMemberMap {
    pub(crate) precise_mappings: HashMap<PreciseServiceImplKind, HashMap<syn::Path, syn::Member>>,
    pub(crate) specific_mappings: HashMap<syn::Path, syn::Member>,
    pub(crate) inheriting_members: Vec<syn::Member>,
}
