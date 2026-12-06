use bevy::{asset::AssetLoader, prelude::*};

use crate::common_plugins::kenney::kenney_atlas::KenneyTextureAtlas;

#[derive(Debug)] // core
//#[derive(Deserialize)] // serde
#[derive(Asset, bevy::reflect::TypePath)] // bevy
pub struct KenneySpritesheet
//<SubTextureName = String>
//where SubTextureName: Send + Sync + bevy::reflect::TypePath,
{
    //pub kenney_atlas: KenneyTextureAtlas<SubTextureName>,
    #[dependency]
    pub image: Handle<Image>,
    #[dependency]
    pub bevy_atlas_layout: Handle<TextureAtlasLayout>,
}

#[derive(Debug)] // core
#[derive(Asset, bevy::reflect::TypePath)] // bevy
pub(super) struct KenneySubTextureAtlas {
    atlas: TextureAtlas,
}

/*
impl<SubTextureName> KenneySpritesheet<SubTextureName>
where
    SubTextureName: Send + Sync + bevy::reflect::TypePath + AsRef<str>,
{
    pub fn find_texture_atlas(&self, name: &str) -> Option<TextureAtlas> {
        for (index, subtex) in self.kenney_atlas.sub_textures.iter().enumerate() {
            if subtex.name.as_ref() == name {
                return Some(TextureAtlas {
                    layout: self.bevy_atlas_layout.clone(),
                    index,
                });
            }
        }
        None
    }
}
*/

//////////////////////////////

#[allow(
    unused,
    reason = "fields are never directly read, just Debug-formatted"
)]
#[derive(Debug)]
pub enum KenneySpritesheetLoaderError {
    IoError(std::io::Error),
    XmlParse {
        filename: String,
        source: serde_xml_rs::Error,
    },
    BadImagePath {
        filename: String,
        image_path: String,
    },
}
impl std::error::Error for KenneySpritesheetLoaderError {}
impl std::fmt::Display for KenneySpritesheetLoaderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

#[derive(Default, bevy::reflect::TypePath)]
pub struct KenneySpritesheetLoader;

impl AssetLoader for KenneySpritesheetLoader {
    type Asset = KenneySpritesheet; //<String>;
    type Settings = ();
    type Error = KenneySpritesheetLoaderError;

    fn extensions(&self) -> &[&str] {
        &["kenneyatlas.xml"]
    }

    async fn load(
        &self,
        reader: &mut dyn bevy::asset::io::Reader,
        _settings: &Self::Settings,
        load_context: &mut bevy::asset::LoadContext<'_>,
    ) -> Result<Self::Asset, Self::Error> {
        let mut buffer = vec![];
        reader
            .read_to_end(&mut buffer)
            .await
            .map_err(Self::Error::IoError)?;

        let kenney_atlas: KenneyTextureAtlas<String> = serde_xml_rs::from_reader(buffer.as_slice())
            .map_err(|err| Self::Error::XmlParse {
                filename: load_context.path().to_string(),
                source: err,
            })?;
        if kenney_atlas.image_path.is_empty() {
            return Err(Self::Error::BadImagePath {
                filename: load_context.path().to_string(),
                image_path: "".to_string(),
            });
        }

        println!("KENNEY SHEET LOADING...");

        /////
        // Load the associated image (nested asset load).
        // XML file's path.
        let image_path: std::path::PathBuf = load_context.path().path().into();
        // Drop XML filename (resulting in dir containing the XML file).
        let Some(image_path) = image_path.parent() else {
            return Err(Self::Error::BadImagePath {
                filename: load_context.path().to_string(),
                image_path: kenney_atlas.image_path,
            });
        };
        // Append relative imagePath from XML to the dirname containing the XML file.
        let image_path = image_path
            .join(kenney_atlas.image_path.clone())
            .to_string_lossy() // should maybe use OsString instead?
            .to_string();
        // Load the image asset.
        let image = load_context.load::<Image>(image_path);

        // Create and add the labeled layout.
        let bevy_atlas_layout =
            load_context.add_labeled_asset("TextureAtlasLayout", kenney_atlas.bevy_atlas_layout());

        // Add labeled assets for each frame, for easy asset path reference.
        for (index, subtex) in kenney_atlas.sub_textures.iter().enumerate() {
            load_context.add_labeled_asset(
                format!("SubTexture/{}", subtex.name),
                KenneySubTextureAtlas {
                    atlas: TextureAtlas {
                        layout: bevy_atlas_layout.clone(),
                        index,
                    },
                },
            );
        }

        Ok(Self::Asset {
            //kenney_atlas,
            image,
            bevy_atlas_layout,
        })
    }
}
