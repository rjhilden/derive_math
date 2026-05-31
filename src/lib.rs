use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::quote;
use syn::{DeriveInput, Ident, Index, Type, parse_macro_input};

struct NamedStructData<'a> {
    ident: &'a Ident,
    field_idents: Vec<Ident>,
    field_types: Vec<&'a Type>,
}

struct TupleStructData<'a> {
    ident: &'a Ident,
    field_idents: Vec<Index>,
    field_types: Vec<&'a Type>,
}

enum StructData<'a> {
    Named(NamedStructData<'a>),
    Tuple(TupleStructData<'a>),
}

fn parse_data<'a>(input: &'a DeriveInput) -> StructData<'a> {
    match &input.data {
        syn::Data::Struct(data_struct) => match &data_struct.fields {
            syn::Fields::Named(fields_named) => StructData::Named(NamedStructData {
                ident: &input.ident,
                field_idents: fields_named
                    .named
                    .iter()
                    .map(|f| f.ident.clone().expect("named fields to have a name"))
                    .collect(),
                field_types: fields_named.named.iter().map(|f| &f.ty).collect(),
            }),
            syn::Fields::Unnamed(fields_unnamed) => StructData::Tuple(TupleStructData {
                ident: &input.ident,
                field_idents: fields_unnamed
                    .unnamed
                    .iter()
                    .enumerate()
                    .map(|(i, _)| Index::from(i))
                    .collect(),
                field_types: fields_unnamed.unnamed.iter().map(|f| &f.ty).collect(),
            }),
            _ => panic!("mathematical operators can not be derived from unit structs"),
        },
        _ => panic!("mathematical operators can only be derived from structs"),
    }
}

fn quoted_generic_operator_impl(data: &StructData, trait_name: &str, fn_name: &str) -> TokenStream {
    let trait_ident = Ident::new(trait_name, Span::call_site());
    let fn_ident = Ident::new(fn_name, Span::call_site());

    match data {
        StructData::Named(NamedStructData { ident, field_idents, field_types }) => quote! {
            impl ::std::ops::#trait_ident for #ident {
                type Output = Self;
                fn #fn_ident(self, rhs: Self) -> Self::Output {
                    Self::Output {
                        #(#field_idents: <#field_types as ::std::ops::#trait_ident>::#fn_ident(self.#field_idents, rhs.#field_idents),)*
                    }
                }
            }
        },
        StructData::Tuple(TupleStructData { ident, field_idents, field_types }) => quote! {
            impl ::std::ops::#trait_ident for #ident {
                type Output = Self;
                fn #fn_ident(self, rhs: Self) -> Self::Output {
                    #ident(#(<#field_types as ::std::ops::#trait_ident>::#fn_ident(self.#field_idents, rhs.#field_idents)),*)
                }
            }
        },
    }.into()
}

fn quoted_generic_assign_operator_impl(
    data: &StructData,
    trait_name: &str,
    fn_name: &str,
) -> TokenStream {
    let trait_ident = Ident::new(trait_name, Span::call_site());
    let fn_ident = Ident::new(fn_name, Span::call_site());

    match data {
        StructData::Named(NamedStructData { ident, field_idents, field_types }) => quote! {
            impl ::std::ops::#trait_ident for #ident {
                fn #fn_ident(&mut self, rhs: Self) {
                    #(<#field_types as ::std::ops::#trait_ident>::#fn_ident(&mut self.#field_idents, rhs.#field_idents);)*
                }
            }
        },
        StructData::Tuple(TupleStructData { ident, field_idents, field_types }) => quote! {
            impl ::std::ops::#trait_ident for #ident {
                fn #fn_ident(&mut self, rhs: Self) {
                    #(<#field_types as ::std::ops::#trait_ident>::#fn_ident(&mut self.#field_idents, rhs.#field_idents);)*
                }
            }
        },
    }.into()
}

#[proc_macro_derive(NegOperator)]
pub fn derive_neg(stream: TokenStream) -> TokenStream {
    let input = parse_macro_input!(stream as DeriveInput);
    let data = parse_data(&input);

    match data {
        StructData::Named(NamedStructData { ident, field_idents, field_types }) => quote! {
            impl ::std::ops::Neg for #ident {
                type Output = Self;
                fn neg(self) -> Self::Output {
                    Self::Output {
                        #(#field_idents: <#field_types as ::std::ops::Neg>::neg(self.#field_idents),)*
                    }
                }
            }
        },
        StructData::Tuple(TupleStructData { ident, field_idents, field_types }) => quote! {
            impl ::std::ops::Neg for #ident {
                type Output = Self;
                fn neg(self) -> Self::Output {
                    #ident(#(<#field_types as ::std::ops::Neg>::neg(self.#field_idents)),*)
                }
            }
        },
    }.into()
}

#[proc_macro_derive(AddOperator)]
pub fn derive_add(stream: TokenStream) -> TokenStream {
    let input = parse_macro_input!(stream as DeriveInput);
    let data = parse_data(&input);
    quoted_generic_operator_impl(&data, "Add", "add")
}

#[proc_macro_derive(SubOperator)]
pub fn derive_sub(stream: TokenStream) -> TokenStream {
    let input = parse_macro_input!(stream as DeriveInput);
    let data = parse_data(&input);
    quoted_generic_operator_impl(&data, "Sub", "sub")
}

#[proc_macro_derive(MulOperator)]
pub fn derive_mul(stream: TokenStream) -> TokenStream {
    let input = parse_macro_input!(stream as DeriveInput);
    let data = parse_data(&input);
    quoted_generic_operator_impl(&data, "Mul", "mul")
}

#[proc_macro_derive(DivOperator)]
pub fn derive_div(stream: TokenStream) -> TokenStream {
    let input = parse_macro_input!(stream as DeriveInput);
    let data = parse_data(&input);
    quoted_generic_operator_impl(&data, "Div", "div")
}

#[proc_macro_derive(RemOperator)]
pub fn derive_rem(stream: TokenStream) -> TokenStream {
    let input = parse_macro_input!(stream as DeriveInput);
    let data = parse_data(&input);
    quoted_generic_operator_impl(&data, "Rem", "rem")
}

#[proc_macro_derive(AddAssignOperator)]
pub fn derive_add_assign(stream: TokenStream) -> TokenStream {
    let input = parse_macro_input!(stream as DeriveInput);
    let data = parse_data(&input);
    quoted_generic_assign_operator_impl(&data, "AddAssign", "add_assign")
}

#[proc_macro_derive(SubAssignOperator)]
pub fn derive_sub_assign(stream: TokenStream) -> TokenStream {
    let input = parse_macro_input!(stream as DeriveInput);
    let data = parse_data(&input);
    quoted_generic_assign_operator_impl(&data, "SubAssign", "sub_assign")
}

#[proc_macro_derive(MulAssignOperator)]
pub fn derive_mul_assign(stream: TokenStream) -> TokenStream {
    let input = parse_macro_input!(stream as DeriveInput);
    let data = parse_data(&input);
    quoted_generic_assign_operator_impl(&data, "MulAssign", "mul_assign")
}

#[proc_macro_derive(DivAssignOperator)]
pub fn derive_div_assign(stream: TokenStream) -> TokenStream {
    let input = parse_macro_input!(stream as DeriveInput);
    let data = parse_data(&input);
    quoted_generic_assign_operator_impl(&data, "DivAssign", "div_assign")
}

#[proc_macro_derive(RemAssignOperator)]
pub fn derive_rem_assign(stream: TokenStream) -> TokenStream {
    let input = parse_macro_input!(stream as DeriveInput);
    let data = parse_data(&input);
    quoted_generic_assign_operator_impl(&data, "RemAssign", "rem_assign")
}

fn derive_math_operators(stream: TokenStream, signed: bool) -> TokenStream {
    let parsed = parse_macro_input!(stream as DeriveInput);
    let input: TokenStream = quote! {#parsed}.into();

    let neg: Option<TokenStream2> = signed.then(|| derive_neg(input.clone()).into());
    let fns = vec![
        derive_add,
        derive_sub,
        derive_mul,
        derive_div,
        derive_rem,
        derive_add_assign,
        derive_sub_assign,
        derive_mul_assign,
        derive_div_assign,
        derive_rem_assign,
    ];
    let bin_ops = fns.iter().map(|f| TokenStream2::from(f(input.clone())));

    quote! {
        #neg
        #(#bin_ops)*
    }
    .into()
}

#[proc_macro_derive(MathOperators)]
pub fn derive_signed_math_operators(stream: TokenStream) -> TokenStream {
    derive_math_operators(stream, true)
}

#[proc_macro_derive(UnsignedMathOperators)]
pub fn derive_unsigned_math_operators(stream: TokenStream) -> TokenStream {
    derive_math_operators(stream, false)
}
