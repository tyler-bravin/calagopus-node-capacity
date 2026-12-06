use shared::{
    State,
    extensions::{Extension, ExtensionRouteBuilder},
};

mod overview;

#[derive(Default)]
pub struct ExtensionStruct;

#[async_trait::async_trait]
impl Extension for ExtensionStruct {
    async fn initialize_router(
        &mut self,
        state: State,
        builder: ExtensionRouteBuilder,
    ) -> ExtensionRouteBuilder {
        builder.add_admin_api_router(|router| {
            router.nest(
                "/extensions/dev.tylerbravin.capacity",
                overview::router(&state),
            )
        })
    }
}
