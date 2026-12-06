use bevy::prelude::*;

pub struct LoadWaiterPlugin;
impl Plugin for LoadWaiterPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(LoadingData::default())
            .add_systems(Update, update_loading_data);
    }
}

#[derive(Resource, Debug, Default)]
pub struct LoadingData {
    loading_assets: Vec<UntypedHandle>,
    loading: bool,
}

impl LoadingData {
    pub fn wait_for(&mut self, asset_handle: UntypedHandle) {
        self.loading_assets.push(asset_handle);
    }
}

fn update_loading_data(mut loading_data: ResMut<LoadingData>, asset_server: Res<AssetServer>) {
    let still_loading = !loading_data.loading_assets.is_empty();

    match (loading_data.loading, still_loading) {
        (true, false) => {
            println!("ALL ASSET LOADED");
        }
        (false, true) => {
            println!("BEGAN LOADING");
        }
        (_, _) => (),
    }

    if still_loading {
        // Remove loaded assets from watcher list.
        loading_data.loading_assets.retain(|asset| {
            asset_server
                .get_recursive_dependency_load_state(asset)
                .is_none_or(|state| !state.is_loaded())
        });
    }

    loading_data.loading = still_loading;
}
