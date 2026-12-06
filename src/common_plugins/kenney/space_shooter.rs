use bevy::prelude::*;
use serde::Deserialize;
use std::io::Read as _;

use crate::common_plugins::kenney::kenney_atlas;

pub const SHEET_PNG: &str = "kenney_space-shooter-remastered/Spritesheet/sheet.png";
pub const SHEET_XML: &str =
    "kenney_space-shooter-remastered/Spritesheet/sheet.kenneyspritesheet.xml";

#[allow(non_camel_case_types)]
#[derive(Resource, Default)]
pub struct SpaceShooterResources {
    pub image: Handle<Image>,
    pub atlas_layout: Handle<TextureAtlasLayout>,
}

pub fn sprite_component(element: Element, handles: &SpaceShooterResources) -> Sprite {
    Sprite::from_atlas_image(
        handles.image.clone(),
        TextureAtlas {
            layout: handles.atlas_layout.clone(),
            index: element as usize,
        },
    )
}

/// Unerlying value MUST match spritesheet order.
#[repr(u32)]
#[derive(Debug, Clone, Copy, Default)] // core
#[derive(Deserialize)] // serde
pub enum Element {
    #[default]
    #[serde(rename = "beam0.png")]
    Beam0 = 0,
    #[serde(rename = "beam1.png")]
    Beam1,
    #[serde(rename = "beam2.png")]
    Beam2,
    #[serde(rename = "beam3.png")]
    Beam3,
    #[serde(rename = "beam4.png")]
    Beam4,
    #[serde(rename = "beam5.png")]
    Beam5,
    #[serde(rename = "beam6.png")]
    Beam6,
    #[serde(rename = "beamLong1.png")]
    BeamLong1,
    #[serde(rename = "beamLong2.png")]
    BeamLong2,
    #[serde(rename = "bold_silver.png")]
    BoldSilver,
    #[serde(rename = "bolt_bronze.png")]
    BoltBronze,
    #[serde(rename = "bolt_gold.png")]
    BoltGold,
    #[serde(rename = "buttonBlue.png")]
    ButtonBlue,
    #[serde(rename = "buttonGreen.png")]
    ButtonGreen,
    #[serde(rename = "buttonRed.png")]
    ButtonRed,
    #[serde(rename = "buttonYellow.png")]
    ButtonYellow,
    #[serde(rename = "cockpitBlue_0.png")]
    CockpitBlue0,
    #[serde(rename = "cockpitBlue_1.png")]
    CockpitBlue1,
    #[serde(rename = "cockpitBlue_2.png")]
    CockpitBlue2,
    #[serde(rename = "cockpitBlue_3.png")]
    CockpitBlue3,
    #[serde(rename = "cockpitBlue_4.png")]
    CockpitBlue4,
    #[serde(rename = "cockpitBlue_5.png")]
    CockpitBlue5,
    #[serde(rename = "cockpitBlue_6.png")]
    CockpitBlue6,
    #[serde(rename = "cockpitBlue_7.png")]
    CockpitBlue7,
    #[serde(rename = "cockpitGreen_0.png")]
    CockpitGreen0,
    #[serde(rename = "cockpitGreen_1.png")]
    CockpitGreen1,
    #[serde(rename = "cockpitGreen_2.png")]
    CockpitGreen2,
    #[serde(rename = "cockpitGreen_3.png")]
    CockpitGreen3,
    #[serde(rename = "cockpitGreen_4.png")]
    CockpitGreen4,
    #[serde(rename = "cockpitGreen_5.png")]
    CockpitGreen5,
    #[serde(rename = "cockpitGreen_6.png")]
    CockpitGreen6,
    #[serde(rename = "cockpitGreen_7.png")]
    CockpitGreen7,
    #[serde(rename = "cockpitRed_0.png")]
    CockpitRed0,
    #[serde(rename = "cockpitRed_1.png")]
    CockpitRed1,
    #[serde(rename = "cockpitRed_2.png")]
    CockpitRed2,
    #[serde(rename = "cockpitRed_3.png")]
    CockpitRed3,
    #[serde(rename = "cockpitRed_4.png")]
    CockpitRed4,
    #[serde(rename = "cockpitRed_5.png")]
    CockpitRed5,
    #[serde(rename = "cockpitRed_6.png")]
    CockpitRed6,
    #[serde(rename = "cockpitRed_7.png")]
    CockpitRed7,
    #[serde(rename = "cockpitYellow_0.png")]
    CockpitYellow0,
    #[serde(rename = "cockpitYellow_1.png")]
    CockpitYellow1,
    #[serde(rename = "cockpitYellow_2.png")]
    CockpitYellow2,
    #[serde(rename = "cockpitYellow_3.png")]
    CockpitYellow3,
    #[serde(rename = "cockpitYellow_4.png")]
    CockpitYellow4,
    #[serde(rename = "cockpitYellow_5.png")]
    CockpitYellow5,
    #[serde(rename = "cockpitYellow_6.png")]
    CockpitYellow6,
    #[serde(rename = "cockpitYellow_7.png")]
    CockpitYellow7,
    #[serde(rename = "cursor.png")]
    Cursor,
    #[serde(rename = "enemyBlack1.png")]
    EnemyBlack1,
    #[serde(rename = "enemyBlack2.png")]
    EnemyBlack2,
    #[serde(rename = "enemyBlack3.png")]
    EnemyBlack3,
    #[serde(rename = "enemyBlack4.png")]
    EnemyBlack4,
    #[serde(rename = "enemyBlack5.png")]
    EnemyBlack5,
    #[serde(rename = "enemyBlue1.png")]
    EnemyBlue1,
    #[serde(rename = "enemyBlue2.png")]
    EnemyBlue2,
    #[serde(rename = "enemyBlue3.png")]
    EnemyBlue3,
    #[serde(rename = "enemyBlue4.png")]
    EnemyBlue4,
    #[serde(rename = "enemyBlue5.png")]
    EnemyBlue5,
    #[serde(rename = "enemyGreen1.png")]
    EnemyGreen1,
    #[serde(rename = "enemyGreen2.png")]
    EnemyGreen2,
    #[serde(rename = "enemyGreen3.png")]
    EnemyGreen3,
    #[serde(rename = "enemyGreen4.png")]
    EnemyGreen4,
    #[serde(rename = "enemyGreen5.png")]
    EnemyGreen5,
    #[serde(rename = "enemyRed1.png")]
    EnemyRed1,
    #[serde(rename = "enemyRed2.png")]
    EnemyRed2,
    #[serde(rename = "enemyRed3.png")]
    EnemyRed3,
    #[serde(rename = "enemyRed4.png")]
    EnemyRed4,
    #[serde(rename = "enemyRed5.png")]
    EnemyRed5,
    #[serde(rename = "engine1.png")]
    Engine1,
    #[serde(rename = "engine2.png")]
    Engine2,
    #[serde(rename = "engine3.png")]
    Engine3,
    #[serde(rename = "engine4.png")]
    Engine4,
    #[serde(rename = "engine5.png")]
    Engine5,
    #[serde(rename = "fire00.png")]
    Fire00,
    #[serde(rename = "fire01.png")]
    Fire01,
    #[serde(rename = "fire02.png")]
    Fire02,
    #[serde(rename = "fire03.png")]
    Fire03,
    #[serde(rename = "fire04.png")]
    Fire04,
    #[serde(rename = "fire05.png")]
    Fire05,
    #[serde(rename = "fire06.png")]
    Fire06,
    #[serde(rename = "fire07.png")]
    Fire07,
    #[serde(rename = "fire08.png")]
    Fire08,
    #[serde(rename = "fire09.png")]
    Fire09,
    #[serde(rename = "fire10.png")]
    Fire10,
    #[serde(rename = "fire11.png")]
    Fire11,
    #[serde(rename = "fire12.png")]
    Fire12,
    #[serde(rename = "fire13.png")]
    Fire13,
    #[serde(rename = "fire14.png")]
    Fire14,
    #[serde(rename = "fire15.png")]
    Fire15,
    #[serde(rename = "fire16.png")]
    Fire16,
    #[serde(rename = "fire17.png")]
    Fire17,
    #[serde(rename = "fire18.png")]
    Fire18,
    #[serde(rename = "fire19.png")]
    Fire19,
    #[serde(rename = "gun00.png")]
    Gun00,
    #[serde(rename = "gun01.png")]
    Gun01,
    #[serde(rename = "gun02.png")]
    Gun02,
    #[serde(rename = "gun03.png")]
    Gun03,
    #[serde(rename = "gun04.png")]
    Gun04,
    #[serde(rename = "gun05.png")]
    Gun05,
    #[serde(rename = "gun06.png")]
    Gun06,
    #[serde(rename = "gun07.png")]
    Gun07,
    #[serde(rename = "gun08.png")]
    Gun08,
    #[serde(rename = "gun09.png")]
    Gun09,
    #[serde(rename = "gun10.png")]
    Gun10,
    #[serde(rename = "laserBlue01.png")]
    LaserBlue01,
    #[serde(rename = "laserBlue02.png")]
    LaserBlue02,
    #[serde(rename = "laserBlue03.png")]
    LaserBlue03,
    #[serde(rename = "laserBlue04.png")]
    LaserBlue04,
    #[serde(rename = "laserBlue05.png")]
    LaserBlue05,
    #[serde(rename = "laserBlue06.png")]
    LaserBlue06,
    #[serde(rename = "laserBlue07.png")]
    LaserBlue07,
    #[serde(rename = "laserBlue08.png")]
    LaserBlue08,
    #[serde(rename = "laserBlue09.png")]
    LaserBlue09,
    #[serde(rename = "laserBlue10.png")]
    LaserBlue10,
    #[serde(rename = "laserBlue11.png")]
    LaserBlue11,
    #[serde(rename = "laserBlue12.png")]
    LaserBlue12,
    #[serde(rename = "laserBlue13.png")]
    LaserBlue13,
    #[serde(rename = "laserBlue14.png")]
    LaserBlue14,
    #[serde(rename = "laserBlue15.png")]
    LaserBlue15,
    #[serde(rename = "laserBlue16.png")]
    LaserBlue16,
    #[serde(rename = "laserGreen01.png")]
    LaserGreen01,
    #[serde(rename = "laserGreen02.png")]
    LaserGreen02,
    #[serde(rename = "laserGreen03.png")]
    LaserGreen03,
    #[serde(rename = "laserGreen04.png")]
    LaserGreen04,
    #[serde(rename = "laserGreen05.png")]
    LaserGreen05,
    #[serde(rename = "laserGreen06.png")]
    LaserGreen06,
    #[serde(rename = "laserGreen07.png")]
    LaserGreen07,
    #[serde(rename = "laserGreen08.png")]
    LaserGreen08,
    #[serde(rename = "laserGreen09.png")]
    LaserGreen09,
    #[serde(rename = "laserGreen10.png")]
    LaserGreen10,
    #[serde(rename = "laserGreen11.png")]
    LaserGreen11,
    #[serde(rename = "laserGreen12.png")]
    LaserGreen12,
    #[serde(rename = "laserGreen13.png")]
    LaserGreen13,
    #[serde(rename = "laserGreen14.png")]
    LaserGreen14,
    #[serde(rename = "laserGreen15.png")]
    LaserGreen15,
    #[serde(rename = "laserGreen16.png")]
    LaserGreen16,
    #[serde(rename = "laserRed01.png")]
    LaserRed01,
    #[serde(rename = "laserRed02.png")]
    LaserRed02,
    #[serde(rename = "laserRed03.png")]
    LaserRed03,
    #[serde(rename = "laserRed04.png")]
    LaserRed04,
    #[serde(rename = "laserRed05.png")]
    LaserRed05,
    #[serde(rename = "laserRed06.png")]
    LaserRed06,
    #[serde(rename = "laserRed07.png")]
    LaserRed07,
    #[serde(rename = "laserRed08.png")]
    LaserRed08,
    #[serde(rename = "laserRed09.png")]
    LaserRed09,
    #[serde(rename = "laserRed10.png")]
    LaserRed10,
    #[serde(rename = "laserRed11.png")]
    LaserRed11,
    #[serde(rename = "laserRed12.png")]
    LaserRed12,
    #[serde(rename = "laserRed13.png")]
    LaserRed13,
    #[serde(rename = "laserRed14.png")]
    LaserRed14,
    #[serde(rename = "laserRed15.png")]
    LaserRed15,
    #[serde(rename = "laserRed16.png")]
    LaserRed16,
    #[serde(rename = "meteorBrown_big1.png")]
    MeteorBrownBig1,
    #[serde(rename = "meteorBrown_big2.png")]
    MeteorBrownBig2,
    #[serde(rename = "meteorBrown_big3.png")]
    MeteorBrownBig3,
    #[serde(rename = "meteorBrown_big4.png")]
    MeteorBrownBig4,
    #[serde(rename = "meteorBrown_med1.png")]
    MeteorBrownMed1,
    #[serde(rename = "meteorBrown_med3.png")]
    MeteorBrownMed3,
    #[serde(rename = "meteorBrown_small1.png")]
    MeteorBrownSmall1,
    #[serde(rename = "meteorBrown_small2.png")]
    MeteorBrownSmall2,
    #[serde(rename = "meteorBrown_tiny1.png")]
    MeteorBrownTiny1,
    #[serde(rename = "meteorBrown_tiny2.png")]
    MeteorBrownTiny2,
    #[serde(rename = "meteorGrey_big1.png")]
    MeteorGreyBig1,
    #[serde(rename = "meteorGrey_big2.png")]
    MeteorGreyBig2,
    #[serde(rename = "meteorGrey_big3.png")]
    MeteorGreyBig3,
    #[serde(rename = "meteorGrey_big4.png")]
    MeteorGreyBig4,
    #[serde(rename = "meteorGrey_med1.png")]
    MeteorGreyMed1,
    #[serde(rename = "meteorGrey_med2.png")]
    MeteorGreyMed2,
    #[serde(rename = "meteorGrey_small1.png")]
    MeteorGreySmall1,
    #[serde(rename = "meteorGrey_small2.png")]
    MeteorGreySmall2,
    #[serde(rename = "meteorGrey_tiny1.png")]
    MeteorGreyTiny1,
    #[serde(rename = "meteorGrey_tiny2.png")]
    MeteorGreyTiny2,
    #[serde(rename = "numeral0.png")]
    Numeral0,
    #[serde(rename = "numeral1.png")]
    Numeral1,
    #[serde(rename = "numeral2.png")]
    Numeral2,
    #[serde(rename = "numeral3.png")]
    Numeral3,
    #[serde(rename = "numeral4.png")]
    Numeral4,
    #[serde(rename = "numeral5.png")]
    Numeral5,
    #[serde(rename = "numeral6.png")]
    Numeral6,
    #[serde(rename = "numeral7.png")]
    Numeral7,
    #[serde(rename = "numeral8.png")]
    Numeral8,
    #[serde(rename = "numeral9.png")]
    Numeral9,
    #[serde(rename = "numeralX.png")]
    NumeralX,
    #[serde(rename = "pill_blue.png")]
    PillBlue,
    #[serde(rename = "pill_green.png")]
    PillGreen,
    #[serde(rename = "pill_red.png")]
    PillRed,
    #[serde(rename = "pill_yellow.png")]
    PillYellow,
    #[serde(rename = "playerLife1_blue.png")]
    PlayerLife1Blue,
    #[serde(rename = "playerLife1_green.png")]
    PlayerLife1Green,
    #[serde(rename = "playerLife1_orange.png")]
    PlayerLife1Orange,
    #[serde(rename = "playerLife1_red.png")]
    PlayerLife1Red,
    #[serde(rename = "playerLife2_blue.png")]
    PlayerLife2Blue,
    #[serde(rename = "playerLife2_green.png")]
    PlayerLife2Green,
    #[serde(rename = "playerLife2_orange.png")]
    PlayerLife2Orange,
    #[serde(rename = "playerLife2_red.png")]
    PlayerLife2Red,
    #[serde(rename = "playerLife3_blue.png")]
    PlayerLife3Blue,
    #[serde(rename = "playerLife3_green.png")]
    PlayerLife3Green,
    #[serde(rename = "playerLife3_orange.png")]
    PlayerLife3Orange,
    #[serde(rename = "playerLife3_red.png")]
    PlayerLife3Red,
    #[serde(rename = "playerShip1_blue.png")]
    PlayerShip1Blue,
    #[serde(rename = "playerShip1_damage1.png")]
    PlayerShip1Damage1,
    #[serde(rename = "playerShip1_damage2.png")]
    PlayerShip1Damage2,
    #[serde(rename = "playerShip1_damage3.png")]
    PlayerShip1Damage3,
    #[serde(rename = "playerShip1_green.png")]
    PlayerShip1Green,
    #[serde(rename = "playerShip1_orange.png")]
    PlayerShip1Orange,
    #[serde(rename = "playerShip1_red.png")]
    PlayerShip1Red,
    #[serde(rename = "playerShip2_blue.png")]
    PlayerShip2Blue,
    #[serde(rename = "playerShip2_damage1.png")]
    PlayerShip2Damage1,
    #[serde(rename = "playerShip2_damage2.png")]
    PlayerShip2Damage2,
    #[serde(rename = "playerShip2_damage3.png")]
    PlayerShip2Damage3,
    #[serde(rename = "playerShip2_green.png")]
    PlayerShip2Green,
    #[serde(rename = "playerShip2_orange.png")]
    PlayerShip2Orange,
    #[serde(rename = "playerShip2_red.png")]
    PlayerShip2Red,
    #[serde(rename = "playerShip3_blue.png")]
    PlayerShip3Blue,
    #[serde(rename = "playerShip3_damage1.png")]
    PlayerShip3Damage1,
    #[serde(rename = "playerShip3_damage2.png")]
    PlayerShip3Damage2,
    #[serde(rename = "playerShip3_damage3.png")]
    PlayerShip3Damage3,
    #[serde(rename = "playerShip3_green.png")]
    PlayerShip3Green,
    #[serde(rename = "playerShip3_orange.png")]
    PlayerShip3Orange,
    #[serde(rename = "playerShip3_red.png")]
    PlayerShip3Red,
    #[serde(rename = "powerupBlue.png")]
    PowerupBlue,
    #[serde(rename = "powerupBlue_bolt.png")]
    PowerupBlueBolt,
    #[serde(rename = "powerupBlue_shield.png")]
    PowerupBlueShield,
    #[serde(rename = "powerupBlue_star.png")]
    PowerupBlueStar,
    #[serde(rename = "powerupGreen.png")]
    PowerupGreen,
    #[serde(rename = "powerupGreen_bolt.png")]
    PowerupGreenBolt,
    #[serde(rename = "powerupGreen_shield.png")]
    PowerupGreenShield,
    #[serde(rename = "powerupGreen_star.png")]
    PowerupGreenStar,
    #[serde(rename = "powerupRed.png")]
    PowerupRed,
    #[serde(rename = "powerupRed_bolt.png")]
    PowerupRedBolt,
    #[serde(rename = "powerupRed_shield.png")]
    PowerupRedShield,
    #[serde(rename = "powerupRed_star.png")]
    PowerupRedStar,
    #[serde(rename = "powerupYellow.png")]
    PowerupYellow,
    #[serde(rename = "powerupYellow_bolt.png")]
    PowerupYellowBolt,
    #[serde(rename = "powerupYellow_shield.png")]
    PowerupYellowShield,
    #[serde(rename = "powerupYellow_star.png")]
    PowerupYellowStar,
    #[serde(rename = "scratch1.png")]
    Scratch1,
    #[serde(rename = "scratch2.png")]
    Scratch2,
    #[serde(rename = "scratch3.png")]
    Scratch3,
    #[serde(rename = "shield1.png")]
    Shield1,
    #[serde(rename = "shield2.png")]
    Shield2,
    #[serde(rename = "shield3.png")]
    Shield3,
    #[serde(rename = "shield_bronze.png")]
    ShieldBronze,
    #[serde(rename = "shield_gold.png")]
    ShieldGold,
    #[serde(rename = "shield_silver.png")]
    ShieldSilver,
    #[serde(rename = "speed.png")]
    Speed,
    #[serde(rename = "star1.png")]
    Star1,
    #[serde(rename = "star2.png")]
    Star2,
    #[serde(rename = "star3.png")]
    Star3,
    #[serde(rename = "star_bronze.png")]
    StarBronze,
    #[serde(rename = "star_gold.png")]
    StarGold,
    #[serde(rename = "star_silver.png")]
    StarSilver,
    #[serde(rename = "things_bronze.png")]
    ThingsBronze,
    #[serde(rename = "things_gold.png")]
    ThingsGold,
    #[serde(rename = "things_silver.png")]
    ThingsSilver,
    #[serde(rename = "turretBase_big.png")]
    TurretBaseBig,
    #[serde(rename = "turretBase_small.png")]
    TurretBaseSmall,
    #[serde(rename = "ufoBlue.png")]
    UfoBlue,
    #[serde(rename = "ufoGreen.png")]
    UfoGreen,
    #[serde(rename = "ufoRed.png")]
    UfoRed,
    #[serde(rename = "ufoYellow.png")]
    UfoYellow,
    #[serde(rename = "wingBlue_0.png")]
    WingBlue0,
    #[serde(rename = "wingBlue_1.png")]
    WingBlue1,
    #[serde(rename = "wingBlue_2.png")]
    WingBlue2,
    #[serde(rename = "wingBlue_3.png")]
    WingBlue3,
    #[serde(rename = "wingBlue_4.png")]
    WingBlue4,
    #[serde(rename = "wingBlue_5.png")]
    WingBlue5,
    #[serde(rename = "wingBlue_6.png")]
    WingBlue6,
    #[serde(rename = "wingBlue_7.png")]
    WingBlue7,
    #[serde(rename = "wingGreen_0.png")]
    WingGreen0,
    #[serde(rename = "wingGreen_1.png")]
    WingGreen1,
    #[serde(rename = "wingGreen_2.png")]
    WingGreen2,
    #[serde(rename = "wingGreen_3.png")]
    WingGreen3,
    #[serde(rename = "wingGreen_4.png")]
    WingGreen4,
    #[serde(rename = "wingGreen_5.png")]
    WingGreen5,
    #[serde(rename = "wingGreen_6.png")]
    WingGreen6,
    #[serde(rename = "wingGreen_7.png")]
    WingGreen7,
    #[serde(rename = "wingRed_0.png")]
    WingRed0,
    #[serde(rename = "wingRed_1.png")]
    WingRed1,
    #[serde(rename = "wingRed_2.png")]
    WingRed2,
    #[serde(rename = "wingRed_3.png")]
    WingRed3,
    #[serde(rename = "wingRed_4.png")]
    WingRed4,
    #[serde(rename = "wingRed_5.png")]
    WingRed5,
    #[serde(rename = "wingRed_6.png")]
    WingRed6,
    #[serde(rename = "wingRed_7.png")]
    WingRed7,
    #[serde(rename = "wingYellow_0.png")]
    WingYellow0,
    #[serde(rename = "wingYellow_1.png")]
    WingYellow1,
    #[serde(rename = "wingYellow_2.png")]
    WingYellow2,
    #[serde(rename = "wingYellow_3.png")]
    WingYellow3,
    #[serde(rename = "wingYellow_4.png")]
    WingYellow4,
    #[serde(rename = "wingYellow_5.png")]
    WingYellow5,
    #[serde(rename = "wingYellow_6.png")]
    WingYellow6,
    #[serde(rename = "wingYellow_7.png")]
    WingYellow7,
}

pub(super) fn load_assets(
    asset_server: ResMut<AssetServer>,
    mut handles: ResMut<SpaceShooterResources>,
) {
    handles.image = asset_server.load(SHEET_PNG);

    let mut f = std::fs::File::open(format!("assets/{SHEET_XML}"))
        .expect("Kenney space-shooter atlas XML file should exist");
    let mut buffer = vec![];
    f.read_to_end(&mut buffer)
        .expect("should be able to read whole Kenney space-shooter XML file");
    drop(f);
    let atlas: kenney_atlas::KenneyTextureAtlas<Element> =
        serde_xml_rs::from_reader(buffer.as_slice())
            .expect("parse of tested Kenney texture atlas should succeed");
    handles.atlas_layout = asset_server.add(atlas.bevy_atlas_layout());
}

#[test]
fn kenney_spritesheet_space_shooter() {
    use kenney_atlas::KenneyTextureAtlas;

    let s = include_str!(
        "../../../assets/kenney_space-shooter-remastered/Spritesheet/sheet.kenneyspritesheet.xml"
    );
    let atlas: KenneyTextureAtlas<Element> = serde_xml_rs::from_str(s).unwrap();
    assert!(!atlas.sub_textures.is_empty());

    // check element order
    for (index, subtex) in atlas.sub_textures.iter().enumerate() {
        assert_eq!(index, subtex.name as usize);
    }

    let bevy_atlas = atlas.bevy_atlas_layout();
    assert!(bevy_atlas.size.x <= 1024);
    assert!(bevy_atlas.size.y <= 1024);
    assert_eq!(
        bevy_atlas.textures.len(),
        (Element::WingYellow7 as u32 + 1) as usize
    );

    // first element
    assert_eq!(
        bevy_atlas.textures.get(Element::Beam0 as usize),
        Some(&URect::new(143, 377, 143 + 43, 377 + 31))
    );
    // upper-left-most element
    assert_eq!(
        bevy_atlas.textures.get(Element::ButtonRed as usize),
        Some(&URect::new(0, 0, 222, 39))
    );
    // arbitrary element
    assert_eq!(
        bevy_atlas.textures.get(Element::PlayerShip1Blue as usize),
        Some(&URect::new(211, 941, 211 + 99, 941 + 75))
    );
}
