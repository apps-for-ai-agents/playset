pub(crate) use crate::geo::*;
pub(crate) use crate::model::*;
pub(crate) use crate::util::*;
pub(crate) use crate::{ColliderHint, Prefab, PrefabInfo, Rig};
pub(crate) use glam::{Vec2, Vec3};
pub(crate) use playset_scene::flags;

mod animals;
mod buildings;
mod desert;
mod dungeon;
mod characters;
mod kits;
mod nature;
pub mod pal;
mod prims;
mod props;
mod sea;
mod space;
mod vehicles;
mod winter;

pub(crate) fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

pub fn water_prefab(w: f32, d: f32, cells: u32, color: Option<Vec3>) -> Prefab {
    let n = if cells == 0 { ((w.max(d) / 2.0).ceil() as usize).clamp(4, 128) } else { cells as usize };
    let nx = ((n as f32) * (w / w.max(d))).ceil().max(1.0) as usize;
    let nz = ((n as f32) * (d / w.max(d))).ceil().max(1.0) as usize;
    let mut m = Model::new(7);
    m.ground_ao = false;
    let col = color.unwrap_or_else(|| c(pal::WATER));
    m.add(plane(w, d, nx, nz), Xf::id(), Look::flat(col).rough(0.08).jit(0.02).no_occ().no_ao());
    m.finish(Rig::None, ColliderHint::None, flags::WATER & !0, Vec3::ONE).without_shadow_cast()
}

impl Prefab {
    pub(crate) fn without_shadow_cast(mut self) -> Prefab {
        self.flags &= !flags::CAST_SHADOW;
        self
    }
    pub(crate) fn with_flags(mut self, f: u32) -> Prefab {
        self.flags |= f;
        self
    }
}

type Build = fn(&mut Ctx) -> Prefab;

macro_rules! registry {
    ($($name:literal $cat:literal $f:path, $about:literal, $params:literal;)*) => {
        pub static REGISTRY: &[(PrefabInfo, Build)] = &[
            $((PrefabInfo { name: $name, category: $cat, about: $about, params: $params }, $f),)*
        ];
    };
}

registry! {
    "block" "primitive" prims::block, "box, bottom at y=0", "size [x,y,z], color, bevel, roughness, metallic, emissive";
    "rounded_block" "primitive" prims::rounded_block, "bevelled box", "size, color, bevel";
    "sphere" "primitive" prims::sphere, "low-poly sphere centred on the pivot", "size, color, detail 0-3, smooth";
    "cylinder" "primitive" prims::cylinder_p, "cylinder, bottom at y=0", "size, color, segments";
    "cone" "primitive" prims::cone_p, "cone, bottom at y=0", "size, color, segments";
    "capsule" "primitive" prims::capsule_p, "smooth capsule, bottom at y=0", "size [diameter,height,diameter], color";
    "torus" "primitive" prims::torus_p, "ring lying flat", "size [diameter,thickness,diameter], color, thickness";
    "ramp" "primitive" prims::ramp, "wedge rising toward -z", "size [width,height,length], color";
    "prism" "primitive" prims::prism_p, "n-sided prism, bottom at y=0", "size, sides, color";
    "plane" "primitive" prims::plane_p, "flat subdivided ground plane", "size [x,_,z], cells, color";
    "water" "primitive" prims::water, "water surface (renderer animates it)", "size [x,_,z], cells, color";
    "composite" "primitive" prims::composite, "model built from JSON parts [{shape, size, at, rot, color, part}] or embedded prefabs", "parts, rig, collider, color, scale";
    "tree" "nature" nature::tree, "round leafy tree", "seed, color (leaves), trunk, height";
    "pine" "nature" nature::pine, "conifer of stacked cones", "seed, color, tiers, snow";
    "palm" "nature" nature::palm, "palm tree with curved trunk", "seed, color, height";
    "birch" "nature" nature::birch, "slim white birch", "seed, color";
    "dead_tree" "nature" nature::dead_tree, "bare branching tree", "seed, color";
    "bush" "nature" nature::bush, "round bush", "seed, color, berries";
    "rock" "nature" nature::rock, "rounded rock", "seed, color, moss";
    "rock_flat" "nature" nature::rock_flat, "flat slab rock", "seed, color, moss";
    "rock_tall" "nature" nature::rock_tall, "tall pointed rock spire", "seed, color";
    "boulder" "nature" nature::boulder, "large mossy boulder", "seed, color, moss";
    "cliff" "nature" nature::cliff, "chunky layered cliff block", "seed, color, width, height";
    "grass" "nature" nature::grass, "grass tuft (sways in wind)", "seed, color";
    "flowers" "nature" nature::flowers, "small flower patch", "seed, color";
    "mushroom" "nature" nature::mushroom, "spotted toadstool", "seed, color";
    "log" "nature" nature::log, "fallen log", "seed, color, length";
    "stump" "nature" nature::stump, "tree stump", "seed, color";
    "cloud" "nature" nature::cloud, "puffy cloud", "seed, color";
    "mountain" "nature" nature::mountain, "distant mountain with snow cap", "seed, color, snow";
    "floating_island" "nature" nature::floating_island, "floating island: grass top with an irregular rim, rocky underside tapering to a point, hanging roots; pivot at the centre of the grass rim (top is y=0)", "seed, color (grass), earth, rock, radius, depth, decor";
    "cactus" "nature" nature::cactus, "saguaro cactus", "seed, color";
    "mesa" "nature" desert::mesa, "layered red rock butte with strata bands, scree skirt, sometimes two tiers, shrubs and boulders", "seed, color (rock), height, radius";
    "arch_rock" "nature" desert::arch_rock, "natural sandstone arch with strata bands, rubble and shrubs at the feet", "seed, color (rock), span, height";
    "crate" "prop" props::crate_, "wooden crate", "seed, color";
    "barrel" "prop" props::barrel, "wooden barrel", "seed, color";
    "coin" "pickup" props::coin, "spinning gold coin", "color";
    "gem" "pickup" props::gem, "faceted gem", "color";
    "heart" "pickup" props::heart, "heart pickup", "color";
    "key" "pickup" props::key, "golden key", "color";
    "star" "pickup" props::star, "five-point star pickup", "color";
    "chest" "prop" props::chest, "treasure chest, part lid opens with action", "color";
    "flag" "prop" props::flag, "goal flag on a pole, cloth sways", "color, height";
    "checkpoint" "prop" props::checkpoint, "checkpoint / start-finish arch", "color, width";
    "sign" "prop" props::sign, "wooden signpost", "color";
    "fence" "prop" props::fence, "fence segment along x", "color, length";
    "lamp" "prop" props::lamp, "street lamp post (emissive)", "color";
    "torch" "prop" props::torch, "wall/ground torch with flame (emissive)", "color";
    "bench" "prop" props::bench, "park bench", "color";
    "well" "prop" props::well, "stone well with roof", "color";
    "cannon" "prop" props::cannon, "cannon, part recoil, socket muzzle", "color";
    "bomb" "prop" props::bomb, "round bomb with fuse", "color";
    "spring" "prop" props::spring, "spring pad, part top extends with action", "color";
    "spikes" "hazard" props::spikes, "spike trap tile", "color, width";
    "button" "prop" props::button, "floor button, part cap presses with action", "color";
    "door" "prop" props::door, "wooden door in a frame, part door swings with action", "color";
    "portal" "prop" props::portal, "glowing portal ring", "color";
    "target" "prop" props::target, "archery target", "color";
    "traffic_cone" "prop" props::traffic_cone, "traffic cone", "color";
    "tyres" "prop" props::tyres, "stack of tyres", "color, count";
    "platform" "prop" props::platform, "grass-topped floating platform, top at y=height", "size [w,h,d], color, style grass|stone|wood|ice";
    "marble" "prop" props::marble, "rolling marble ball, pivot at centre", "color";
    "house" "building" buildings::house, "cottage with gable roof", "seed, color (roof), wall, variant 0-2";
    "house_tall" "building" buildings::house_tall, "two-storey townhouse", "seed, color (roof), wall, variant 0-2";
    "hut" "building" buildings::hut, "round thatched hut", "seed, color";
    "tower" "building" buildings::tower, "round stone tower with cone roof", "seed, color (roof)";
    "windmill" "building" buildings::windmill, "windmill, part rotor spins (Spinner)", "seed, color, sail";
    "castle_wall" "building" buildings::castle_wall, "crenellated castle wall segment along x", "color, length";
    "castle_tower" "building" buildings::castle_tower, "castle corner tower with battlements", "color, roof, roof_color";
    "bridge" "building" buildings::bridge, "arched wooden bridge along z", "color, length";
    "barn" "building" buildings::barn, "red barn", "color";
    "market_stall" "building" buildings::market_stall, "market stall with striped awning", "color";
    "fox" "character" animals::fox, "chibi fox hero with bushy white-tipped tail (Biped)", "color (fur), belly";
    "cat" "character" animals::cat, "chibi cat hero with curled tail and whiskers (Biped)", "color (fur), belly";
    "dog" "character" animals::dog, "chibi puppy hero with floppy ears and red collar (Biped)", "color (fur), belly";
    "bunny" "character" animals::bunny, "chibi bunny hero with long ears (Biped)", "color (fur), belly";
    "frog" "character" animals::frog, "chibi frog hero with big eyes on top (Biped)", "color (skin), belly";
    "bear" "character" animals::bear, "chibi bear hero with round ears (Biped)", "color (fur), belly";
    "penguin" "character" animals::penguin, "chibi penguin hero with flipper arms (Biped)", "color (back), belly";
    "duck" "character" animals::duck, "chibi duckling hero with wing arms (Biped)", "color (feathers), belly";
    "pig" "character" animals::pig, "chibi pig hero with snout and curly tail (Biped)", "color (skin), belly";
    "panda" "character" animals::panda, "chibi panda hero (Biped)", "color (white fur), accent (black fur)";
    "skeleton" "character" dungeon::skeleton, "chibi skeleton enemy with glowing eyes and a rusty sword (Biped); variant 1 adds a shield, 2 a horned helmet", "color (bone), glow, variant 0-2";
    "hero" "character" characters::hero, "chibi hero (Biped)", "color (tunic), hair, skin";
    "knight" "character" characters::knight, "armoured knight with sword and shield (Biped)", "color (plume/cloth)";
    "robot" "character" characters::robot, "friendly robot (Biped)", "color";
    "wizard" "character" characters::wizard, "wizard with hat and staff (Biped)", "color";
    "slime" "character" characters::slime, "bouncy slime (Bobber)", "color";
    "bat" "character" characters::bat, "bat (Flyer)", "color";
    "chicken" "character" characters::chicken, "chicken (Biped)", "color";
    "cow" "character" characters::cow, "cow (Quadruped)", "color";
    "sheep" "character" characters::sheep, "fluffy sheep (Quadruped)", "color";
    "ghost" "character" characters::ghost, "floating ghost (Flyer)", "color";
    "golem" "character" characters::golem, "boss rock golem with glowing core (Biped)", "color, glow";
    "asteroid" "space" space::asteroid, "lumpy cratered space rock, pivot at the centre", "seed, color, radius";
    "planet" "space" space::planet, "planet, pivot at the centre: 0 ringed gas giant with a storm spot, 1 ringed ice giant, 2 earthlike with clouds and ice caps, 3 lava world", "seed, variant 0-3, color, radius, ring";
    "satellite" "space" space::satellite, "gold-foil satellite with solar wings and a dish, slow spin (Spinner, part spin)", "color (foil)";
    "space_station" "space" space::space_station, "space station with a spinning habitat ring, solar arrays and a docking port (Spinner, ring is part spin)", "color (accent)";
    "pillar" "dungeon" dungeon::pillar, "stone pillar: 0 round drums, 1 square blocks, 2 broken with rubble; moss at the base", "seed, variant 0-2, color, height, width";
    "dungeon_floor" "dungeon" dungeon::dungeon_floor, "square of flagstone tiles over dark mortar, some cracked or missing, moss in the gaps; top at y 0.15", "seed, color, tiles (per side, 1-8), tile (metres)";
    "snowman" "winter" winter::snowman, "snowman with coal face, carrot nose, stick arms and a striped scarf; hat 0 top hat, 1 beanie, 2 bucket; head sways (Swayer, part crown)", "seed, variant 0-2, color (scarf)";
    "ice_block" "winter" winter::ice_block, "glossy ice block with bevel highlights, cracks, bubbles, snow cap and icicles: 0 cube, 1 tall, 2 slab", "seed, variant 0-2, color";
    "fish" "sea" sea::fish, "cartoon fish, pivot at the centre (Swimmer): 0 clownfish, 1 blue tang, 2 goldfish, 3 striped", "seed, variant 0-3, color";
    "coral" "sea" sea::coral, "coral on a rock: 0 staghorn, 1 brain, 2 sea fan (sways, part sway), 3 tube cluster", "seed, variant 0-3, color";
    "kart" "vehicle" vehicles::kart, "go-kart with driver (Vehicle)", "color, driver";
    "car" "vehicle" vehicles::car, "rounded hatchback car (Vehicle)", "color";
    "truck" "vehicle" vehicles::truck, "pickup truck (Vehicle)", "color";
    "boat" "vehicle" vehicles::boat, "small motor boat", "color";
    "plane_vehicle" "vehicle" vehicles::airplane, "propeller plane (Vehicle, part prop)", "color";
    "spaceship" "vehicle" vehicles::spaceship, "spaceship with glowing engines", "color";
    "tank" "vehicle" vehicles::tank, "cartoon tank (Vehicle, part turret)", "color";
    "wheat" "farm" kits::wheat, "wheat crop, stage 0-3", "stage, seed";
    "carrot" "farm" kits::carrot, "carrot crop, stage 0-3; item: true gives a pulled carrot", "stage, seed, item";
    "pumpkin" "farm" kits::pumpkin, "pumpkin crop, stage 0-3", "stage, seed, color";
    "soil" "farm" kits::soil, "tilled soil plot", "size [x,_,z], wet";
    "watering_can" "farm" kits::watering_can, "watering can", "color";
    "scarecrow" "farm" kits::scarecrow, "scarecrow", "color";
    "tower_arrow" "defense" kits::tower_arrow, "archer tower, socket muzzle", "color, level 1-3";
    "tower_cannon" "defense" kits::tower_cannon, "cannon tower, part turret, socket muzzle", "color, level 1-3";
    "tower_magic" "defense" kits::tower_magic, "magic crystal tower, part spin, socket muzzle", "color, level 1-3";
    "creep" "defense" kits::creep, "small enemy: 0 beetle (Quadruped), 1 blob (Bobber), 2 goblin (Biped)", "color, variant 0-2";
    "ball" "sports" kits::ball, "football, pivot at centre", "color";
    "goal" "sports" kits::goal, "football goal with net", "color, width";
    "bowling_pin" "sports" kits::bowling_pin, "bowling pin", "color";
    "golf_flag" "sports" kits::golf_flag, "golf cup with flag (Swayer)", "color";
    "golf_hole" "sports" kits::golf_hole, "golf cup in a green disc", "color";
    "domino" "sports" kits::domino, "domino tile standing up", "color, seed";
    "plank" "sports" kits::plank, "wooden plank", "color, length";
}

pub static ALIASES: &[(&str, &str)] = &[
    ("meteor", "asteroid"),
    ("space_rock", "asteroid"),
    ("gas_giant", "planet"),
    ("moon", "planet"),
    ("station", "space_station"),
    ("butte", "mesa"),
    ("plateau", "mesa"),
    ("natural_arch", "arch_rock"),
    ("rock_arch", "arch_rock"),
    ("skelly", "skeleton"),
    ("undead", "skeleton"),
    ("column", "pillar"),
    ("tiles", "dungeon_floor"),
    ("floor_tiles", "dungeon_floor"),
    ("flagstones", "dungeon_floor"),
    ("snow_man", "snowman"),
    ("ice", "ice_block"),
    ("ice_cube", "ice_block"),
    ("clownfish", "fish"),
    ("goldfish", "fish"),
    ("reef", "coral"),
    ("island", "floating_island"),
    ("sky_island", "floating_island"),
    ("floating_platform", "floating_island"),
    ("kitten", "cat"),
    ("kitty", "cat"),
    ("puppy", "dog"),
    ("doggo", "dog"),
    ("rabbit", "bunny"),
    ("hare", "bunny"),
    ("bunny_rabbit", "bunny"),
    ("toad", "frog"),
    ("teddy", "bear"),
    ("teddy_bear", "bear"),
    ("duckling", "duck"),
    ("piggy", "pig"),
    ("piglet", "pig"),
    ("panda_bear", "panda"),
    ("little_fox", "fox"),
    ("model", "composite"),
    ("custom", "composite"),
    ("compound", "composite"),
    ("box", "block"),
    ("cube", "block"),
    ("bevel_box", "rounded_block"),
    ("wedge", "ramp"),
    ("ball_primitive", "sphere"),
    ("oak", "tree"),
    ("round_tree", "tree"),
    ("tree_round", "tree"),
    ("fir", "pine"),
    ("pine_tree", "pine"),
    ("spruce", "pine"),
    ("palm_tree", "palm"),
    ("birch_tree", "birch"),
    ("bare_tree", "dead_tree"),
    ("stone", "rock"),
    ("rock_round", "rock"),
    ("slab", "rock_flat"),
    ("spire", "rock_tall"),
    ("cliff_chunk", "cliff"),
    ("grass_tuft", "grass"),
    ("flower", "flowers"),
    ("toadstool", "mushroom"),
    ("box_crate", "crate"),
    ("treasure", "chest"),
    ("goal_flag", "flag"),
    ("arch", "checkpoint"),
    ("start", "checkpoint"),
    ("finish", "checkpoint"),
    ("signpost", "sign"),
    ("lamp_post", "lamp"),
    ("streetlight", "lamp"),
    ("spring_pad", "spring"),
    ("jump_pad", "spring"),
    ("bounce_pad", "spring"),
    ("spike", "spikes"),
    ("trap", "spikes"),
    ("switch", "button"),
    ("teleporter", "portal"),
    ("bullseye", "target"),
    ("cone_traffic", "traffic_cone"),
    ("tyre_stack", "tyres"),
    ("tires", "tyres"),
    ("tire_stack", "tyres"),
    ("cottage", "house"),
    ("townhouse", "house_tall"),
    ("player", "hero"),
    ("character", "hero"),
    ("enemy", "slime"),
    ("blob", "slime"),
    ("boss", "golem"),
    ("go_kart", "kart"),
    ("racer", "kart"),
    ("pickup_truck", "truck"),
    ("airplane", "plane_vehicle"),
    ("aeroplane", "plane_vehicle"),
    ("ship", "spaceship"),
    ("rocket", "spaceship"),
    ("ufo", "spaceship"),
    ("football", "ball"),
    ("soccer_ball", "ball"),
    ("pin", "bowling_pin"),
    ("hole", "golf_hole"),
    ("board", "plank"),
    ("crop", "wheat"),
    ("archer_tower", "tower_arrow"),
    ("cannon_tower", "tower_cannon"),
    ("mage_tower", "tower_magic"),
    ("minion", "creep"),
    ("dirt", "soil"),
    ("stall", "market_stall"),
    ("wall", "castle_wall"),
    ("keep", "castle_tower"),
];
