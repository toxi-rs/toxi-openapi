//! What `#[api]` expands to. Not a public API.
//!
//! The probes pick, per type, the best description available: the type's
//! own [`OperationInput`] when it has one, what the extractor kind alone
//! says (a JSON body of unknown shape) when it does not, and nothing at all
//! for a type Toxi has never heard of. This happens where the handler's
//! types are concrete, so a missing schema is a weaker document, not a
//! compile error. The `strict` feature removes the fallbacks.

#![allow(missing_docs)]

use std::any::TypeId;
use std::marker::PhantomData;

pub use inventory;

pub use crate::describe::DescribeCx;
use crate::describe::{OperationInput, OperationOutput};

/// One `#[api]` handler.
pub struct HandlerDoc {
    pub(crate) handler: fn() -> TypeId,
    pub(crate) describe: fn(&mut DescribeCx<'_>),
}

impl HandlerDoc {
    pub const fn new(handler: fn() -> TypeId, describe: fn(&mut DescribeCx<'_>)) -> Self {
        Self { handler, describe }
    }
}

inventory::collect!(HandlerDoc);

/// Remove the implied `200` when `#[api]` declared another 2xx.
pub fn drop_ok(cx: &mut DescribeCx<'_>) {
    cx.op.responses.remove("200");
}

pub fn type_id_of<T: 'static>(_: &T) -> TypeId {
    TypeId::of::<T>()
}

pub struct Probe<T>(PhantomData<fn() -> T>);

impl<T> Probe<T> {
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Self {
        Probe(PhantomData)
    }
}

pub trait TypedInput {
    fn describe_input(&self, cx: &mut DescribeCx<'_>);
}
impl<T: OperationInput> TypedInput for &&Probe<T> {
    fn describe_input(&self, cx: &mut DescribeCx<'_>) {
        T::describe(cx)
    }
}

pub trait TypedOutput {
    fn describe_output(&self, cx: &mut DescribeCx<'_>);
}
impl<T: OperationOutput> TypedOutput for &&Probe<T> {
    fn describe_output(&self, cx: &mut DescribeCx<'_>) {
        T::describe(cx)
    }
}

pub trait TypedBody {
    fn describe_body(&self, cx: &mut DescribeCx<'_>, status: &str, description: &str);
}
impl<T: schemars::JsonSchema> TypedBody for &Probe<T> {
    fn describe_body(&self, cx: &mut DescribeCx<'_>, status: &str, description: &str) {
        let schema = cx.output_schema::<T>();
        cx.add_response(status, crate::spec::Response::json(description, schema));
    }
}

/// Every probe trait, glob imported by the expansion.
pub mod probes {
    pub use super::{TypedBody, TypedInput, TypedOutput};
    #[cfg(not(feature = "strict"))]
    pub use super::fallback::{AnyBody, AnyInput, AnyOutput, CoarseInput, CoarseOutput};
}

#[cfg(not(feature = "strict"))]
mod fallback {
    use super::{DescribeCx, Probe};
    use crate::generate::{coarse_input, coarse_output};
    use crate::schema::Schema;
    use toxi_core::router::describe::Output;
    use toxi_core::router::IntoHandlerResult;
    use toxi_core::FromRequest;

    // second choice: what core knows about the extractor without its type
    pub trait CoarseInput {
        fn describe_input(&self, cx: &mut DescribeCx<'_>);
    }
    impl<T: FromRequest> CoarseInput for &Probe<T> {
        fn describe_input(&self, cx: &mut DescribeCx<'_>) {
            coarse_input(cx, T::input())
        }
    }

    pub trait CoarseOutput {
        fn describe_output(&self, cx: &mut DescribeCx<'_>);
    }
    impl<T: IntoHandlerResult> CoarseOutput for &Probe<T> {
        fn describe_output(&self, cx: &mut DescribeCx<'_>) {
            coarse_output(cx, T::output());
            if is_result::<T>() {
                crate::describe::impls::error_response(cx);
            }
        }
    }

    fn is_result<T>() -> bool {
        let name = std::any::type_name::<T>();
        name.starts_with("core::result::Result<") || name.starts_with("std::result::Result<")
    }

    // last: the request itself, or a type nobody described
    pub trait AnyInput {
        fn describe_input(&self, cx: &mut DescribeCx<'_>);
    }
    impl<T> AnyInput for Probe<T> {
        fn describe_input(&self, _: &mut DescribeCx<'_>) {}
    }

    pub trait AnyOutput {
        fn describe_output(&self, cx: &mut DescribeCx<'_>);
    }
    impl<T> AnyOutput for Probe<T> {
        fn describe_output(&self, cx: &mut DescribeCx<'_>) {
            coarse_output(cx, Output::Response)
        }
    }

    pub trait AnyBody {
        fn describe_body(&self, cx: &mut DescribeCx<'_>, status: &str, description: &str);
    }
    impl<T> AnyBody for Probe<T> {
        fn describe_body(&self, cx: &mut DescribeCx<'_>, status: &str, description: &str) {
            cx.add_response(status, crate::spec::Response::json(description, Schema::any()));
        }
    }
}
