use crate::error::Result;

use axum::{Json, extract};
use lib_core::model::state::StateBmc;
use lib_core::model::{self, ModelManager};
use serde_json::{Value, json};
use tracing::debug;

pub async fn get_handler(
    extract::State(mm): extract::State<ModelManager>,
) -> Result<Json<Value>> {
    debug!("{:<12} - api_get_states_handler", "HANDLER");

    let states = StateBmc::get_all(&mm).await.map_err(model::Error::from)?;

    // Create the success body.
    let body = Json(json!({
     "result": {
      "success": true,
      "states": states
     }
    }));

    Ok(body)
}
// endregion: --- Register
