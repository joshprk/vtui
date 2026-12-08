use quote::quote;
use syn::{
    parse::{Parse, ParseStream},
    visit_mut::VisitMut,
};

pub(crate) struct ComponentFn {
    func: syn::ItemFn,
}

impl Parse for ComponentFn {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let func = input.parse::<syn::ItemFn>()?;
        if func.sig.inputs.is_empty() {
            return Err(syn::Error::new_spanned(
                &func.sig,
                "expected a Component parameter",
            ));
        }
        for arg in &func.sig.inputs {
            match arg {
                syn::FnArg::Typed(arg) if matches!(&*arg.pat, syn::Pat::Ident(pat) if pat.by_ref.is_none() && pat.subpat.is_none()) =>
                    {}
                _ => return Err(syn::Error::new_spanned(arg, "expected a named parameter")),
            }
        }
        if func.sig.asyncness.is_some()
            || func.sig.constness.is_some()
            || func.sig.unsafety.is_some()
            || func.sig.abi.is_some()
            || func.sig.variadic.is_some()
        {
            return Err(syn::Error::new_spanned(
                &func.sig,
                "expected a plain component function",
            ));
        }
        Ok(Self { func })
    }
}

impl ComponentFn {
    pub fn expand(self) -> proc_macro2::TokenStream {
        let mut func = self.func;
        let mut generics = func.sig.generics.clone();
        let mut anonymous = AnonymousGenerics {
            generics: &mut generics,
        };
        for arg in func.sig.inputs.iter_mut().skip(1) {
            anonymous.visit_fn_arg_mut(arg);
        }
        let name = &func.sig.ident;
        let vis = &func.vis;
        let attrs = &func.attrs;
        let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
        let syn::FnArg::Typed(context) = func.sig.inputs.first().unwrap() else {
            unreachable!()
        };
        let context = &context.pat;
        let props: Vec<_> = func
            .sig
            .inputs
            .iter()
            .skip(1)
            .map(|arg| {
                let syn::FnArg::Typed(arg) = arg else {
                    unreachable!()
                };
                let syn::Pat::Ident(pat) = &*arg.pat else {
                    unreachable!()
                };
                (pat, &arg.ty)
            })
            .collect();
        let fields = props.iter().map(|(pat, ty)| {
            let ident = &pat.ident;
            quote! { #vis #ident: #ty }
        });
        let bindings = props.iter().map(|(pat, _)| pat);
        let definition = if props.is_empty() {
            quote! { #vis struct #name #generics #where_clause; }
        } else {
            quote! { #vis struct #name #generics #where_clause { #(#fields),* } }
        };
        let body = &func.block.stmts;
        let output = &func.sig.output;

        quote! {
            #(#attrs)*
            #[derive(Clone)]
            #definition

            impl #impl_generics ::vtui::prelude::Element for #name #ty_generics #where_clause {
                fn run<'__vtui>(self, #context: ::vtui::prelude::Component<'__vtui>) #output
                where
                    Self: '__vtui,
                {
                    let Self { #(#bindings),* } = self;
                    #(#body)*
                }
            }
        }
    }
}

/// Turns each `impl Trait` in a prop type into a generic parameter on the
/// element struct, since a struct field cannot have an `impl Trait` type.
struct AnonymousGenerics<'a> {
    generics: &'a mut syn::Generics,
}

impl VisitMut for AnonymousGenerics<'_> {
    fn visit_type_mut(&mut self, ty: &mut syn::Type) {
        syn::visit_mut::visit_type_mut(self, ty);

        let syn::Type::ImplTrait(impl_trait) = ty else {
            return;
        };
        let ident = quote::format_ident!("__Impl{}", self.generics.params.len());
        let bounds = &impl_trait.bounds;
        self.generics
            .params
            .push(syn::parse_quote! { #ident: #bounds });
        *ty = syn::parse_quote! { #ident };
    }
}
