"""The second half of the quest book: more chapters, more quests for the old ones, and the order they come in."""
import re
from quests import *
from quests import CHAPTERS as FIRST
from content import PHASES, PHASE_ICONS
Z = "metaae2:"; P_ = "metapower:"; G_ = "metagear:"; XT = "xtonesreworked:"; FB = "factory_blocks:"; MD = "mcwdoors:"; MT = "mcwtrpdoors:"; MF = "mcwfences:"; MP = "mcwpaths:"; SL = "simplylight:"
GROUPS = ["The island", "Machines", "Meta", "Far away"]
old = {c["id"]: c for c in FIRST}
def more(id, *quests): old[id]["quests"] = old[id]["quests"] + list(quests)

ROAD = {
 "meadow": ("Wood, wheat and a first gift.", "2s apple*4"), "grove": ("Every kind of wood grows here. Save some saplings.", "3s bone_meal*12"),
 "quarry": ("Stone at last. The first trial opens too.", "4s torch*24"), "foundry": ("Iron, copper, gold and redstone, all from the deep.", "5s iron_ingot*8"),
 "tides": ("Coral, prismarine and turtles.", "5s glass*24"), "dunes": ("Hot sand and gold. The second trial opens.", "6s gold_ingot*8"),
 "frostline": ("Cold wind, and two villagers in a chest.", "6s emerald*6"), "lush": ("Warm light and glow berries.", "6s lantern*6"),
 "geode": ("Gems and diamonds. The third trial opens.", "8s diamond*2"), "ember": ("The Nether comes up to you. Twin Seed opens in the upgrades.", "9s golden_carrot*8"),
 "starfall": ("Sky stone, certus quartz, and the way into Applied Energistics.", "10s quartz*24"), "hush": ("Dark, quiet and full of sculk.", "10s experience_bottle*16"),
 "hollow": ("The End, one block at a time. The first chest holds a portal.", "12s ender_pearl*8"), "chamber": ("Copper rooms and wind. Watch your footing.", "14s wind_charge*16 heavy_core"),
 "starforge": ("Ancient debris and star metal.", "16s netherite_scrap*4"), "abyss": ("The deep metals. Bring a netherite pickaxe.", "18s netherite_ingot"),
 "prism": ("Blocks of pure gem, and everything Meta is made of.", "20s nether_star"), "wildseed": ("The last phase never ends. In the settings you choose what grows.", "30s netherite_ingot*2 300x")}
journey = chapter("journey", "The Journey", "filled_map", "green", "grass_block", "Eighteen phases, one block. Each opens the next.", [
 Q(p["id"], PHASE_ICONS[p["id"]], p["name"], ("Mine your first blocks. " if n == 0 else f"Reach the {p['name']} phase. ") + ROAD[p["id"]][0], "fn", ROAD[p["id"]][1], PHASES[n - 1]["id"] if n else "",
   frame="challenge" if p["id"] == "wildseed" else "goal" if p["id"] in ("quarry", "geode", "starfall", "starforge") else "task") for n, p in enumerate(PHASES)], flow="snake")

garden = chapter("garden", "Farm and Table", "golden_carrot", "yellow", "hay_block", "Good food keeps you on your feet.", [
 Q("water", "water_bucket", "First, Water", "Hoe some dirt beside water. One water block feeds four blocks around it.", "item stone_hoe iron_hoe wooden_hoe copper_hoe", "2s wheat_seeds*8 carrot*2 potato*2"),
 Q("roots", "carrot", "Root Vegetables", "Get a carrot and a potato.", "all carrot potato", "2s bone_meal*8", "water"),
 Q("baked", "baked_potato", "Straight From the Fire", "Bake a potato.", "item baked_potato", "2s coal*8", "roots"),
 Q("beet", "beetroot_soup", "Red Soup", "Cook beetroot soup.", "item beetroot_soup", "3s beetroot_seeds*4", "roots"),
 Q("pumpkin", "pumpkin_pie", "A Slice of Autumn", "Bake a pumpkin pie.", "item pumpkin_pie", "3s egg*8 sugar*8", "water"),
 Q("melon", "melon_slice", "Mostly Water", "Harvest a melon.", "item melon_slice", "2s melon_seeds*3", "water"),
 Q("cane", "sugar_cane", "Sweet Reeds", "Grow sugar cane beside water.", "item sugar_cane", "2s paper*12", "water"),
 Q("cookie", "cookie", "One More Won't Hurt", "Bake cookies. Cocoa grows on jungle logs.", "item cookie", "3s cocoa_beans*6", "cane"),
 Q("compost", "composter", "Nothing Wasted", "Craft a composter and feed it what you can't eat.", "item composter", "3s bone_meal*24", "melon"),
 Q("berries", "glow_berries", "Food That Shines", "Pick glow berries.", "item glow_berries", "3s glow_berries*12", "cane"),
 Q("golden", "golden_carrot", "Worth Its Weight", "Craft golden carrots, the best food there is.", "item golden_carrot", "4s gold_ingot*6", "baked"),
 Q("stew", "suspicious_stew", "What's in This?", "Make a suspicious stew from two mushrooms and a flower.", "item suspicious_stew", "4s red_mushroom*4 brown_mushroom*4", "beet"),
 Q("apple", "golden_apple", "An Apple a Day", "Craft a golden apple.", "item golden_apple", "6s golden_apple*2", "golden", frame="goal"),
 Q("feast", "cake", "The Big Table", "Have a cake, a pumpkin pie, bread and a golden carrot at least once.", "all cake pumpkin_pie bread golden_carrot", "10s enchanted_golden_apple 100x", "golden pumpkin", frame="challenge"),
])

build = chapter("build", "Room With a View", "bricks", "orange", "bricks", "An island can be pretty, too.", [
 Q("wide", "stone_bricks", "Make It Bigger", "Craft 64 stone bricks. You will need the space.", "many 64 stone_bricks", "3s stone_bricks*64"),
 Q("glass", "glass", "Let the Light In", "Smelt 32 glass.", "many 32 glass", "3s glass*32", "wide"),
 Q("bricks", "bricks", "Red Walls", "Fire clay into 16 brick blocks.", "many 16 bricks", "3s bricks*32", "wide"),
 Q("cutter", "stonecutter", "Clean Cuts", "Craft a stonecutter. It wastes nothing.", "item stonecutter", "3s smooth_stone*64", "wide"),
 Q("lamps", SL + "wall_lamp", "Light Without Fire", "Make a wall lamp, a light bulb or an edge light.", "item " + " ".join(SL + i for i in ("wall_lamp", "lightbulb", "edge_light", "lamp_post")), "4s glowstone*8", "glass", "simplylight"),
 Q("torches", "additional_lights:al_lamp_stone", "Better Than a Torch", "Make a lamp or a torch from Additional Lights.", "item " + " ".join("additional_lights:" + i for i in ("al_lamp_stone", "al_lamp_cobblestone", "al_lamp_oak_planks", "al_torch_oak_planks", "al_torch_birch_planks", "al_torch_cobblestone")), "3s torch*32", "lamps", "additional_lights"),
 Q("door", MD + "oak_barn_door", "Two Hundred Doors", "Craft any of Macaw's doors.", "item " + " ".join(MD + f"{w}_{k}_door" for w in ("oak", "birch", "spruce") for k in ("barn", "modern", "japanese", "western")), "4s iron_ingot*8", "glass", "mcwdoors"),
 Q("hatch", MT + "oak_barn_trapdoor", "Mind the Hatch", "Craft one of Macaw's trapdoors.", "item " + " ".join(MT + f"{w}_{k}_trapdoor" for w in ("oak", "birch", "spruce") for k in ("barn", "beach", "barrel", "glass")), "4s ladder*16", "door", "mcwtrpdoors"),
 Q("fence", MF + "oak_picket_fence", "Good Neighbours", "Craft a fence from Macaw's Fences, so nobody falls off.", "item " + " ".join(MF + f"{w}_{k}" for w in ("oak", "birch", "spruce") for k in ("picket_fence", "horse_fence", "stockade_fence", "hedge")), "3s lead*2", "wide", "mcwfences"),
 Q("path", MP + "stone_flagstone", "Garden Path", "Lay a path from Macaw's Paths.", "item " + " ".join(MP + i for i in ("stone_flagstone", "cobblestone_square_paving", "andesite_flagstone", "blackstone_basket_weave_paving", "andesite_basket_weave_paving", "andesite_clover_paving")), "3s gravel*32", "fence", "mcwpaths"),
 Q("tiles", XT + "agon_block_0", "Sixteen of Everything", "Make a tile from Xtones. Each kind has sixteen patterns.", "item " + " ".join(XT + f"{k}_block_0" for k in ("agon", "azur", "bitt", "cray", "fort")), "5s stone*64", "cutter", "xtonesreworked"),
 Q("factory", FB + "factory", "Looks Like Work", "Make a factory block for your machine hall.", "item " + " ".join(FB + i for i in ("factory", "circuit", "gears", "grate", "metalbox", "hazard", "scaffold")), "5s iron_ingot*12", "tiles", "factory_blocks"),
 Q("packed", "vastcompressed:cobblestone_1", "Nine in One", "Compress cobblestone, dirt or logs. Nine become one, up to nine times.", "item " + " ".join("vastcompressed:" + i for i in ("cobblestone_1", "dirt_1", "oak_log_1", "stone_1")), "4s cobblestone*64", "cutter", "vastcompressed"),
 Q("paint", "painting", "Something for the Wall", "Hang a painting.", "item painting", "3s item_frame*4", "bricks"),
 Q("banner", "white_banner", "Your Own Colours", "Craft a loom and a banner.", "all loom white_banner", "4s white_dye*8 blue_dye*8 red_dye*8", "paint"),
 Q("ghost", "vastcompressed:cobblestone_4", "Six Thousand Stones", "Compress cobblestone four times. That's 6,561 pieces in one block.", "item vastcompressed:cobblestone_4", "15s diamond*8 100x", "packed", "vastcompressed", frame="challenge"),
])

near = chapter("near", "Neighbours", "emerald", "aqua", "cherry_planks", "Villagers, and the boxes they work in.", [
 Q("desk", "lectern", "Find Your Calling", "Craft a workplace for a villager.", "item lectern composter fletching_table smithing_table cartography_table barrel loom stonecutter grindstone", "3s emerald*4"),
 Q("farm", B + "crop_farm", "Farm in a Box", "Craft a crop farm. A villager inside harvests for you.", "item " + B + "crop_farm", "5s wheat*32", "desk", "villagers_in_a_box"),
 Q("fish", B + "fishery", "Fish in a Box", "Craft a fishery.", "item " + B + "fishery", "5s cooked_cod*16", "farm", "villagers_in_a_box"),
 Q("bake", B + "bakery", "Fresh Every Morning", "Craft a bakery.", "item " + B + "bakery", "5s bread*32", "farm", "villagers_in_a_box"),
 Q("ranch", B + "ranch", "Ranch in a Box", "Craft a ranch.", "item " + B + "ranch", "6s leather*16", "farm", "villagers_in_a_box"),
 Q("nursery", B + "nursery", "They Grow Up So Fast", "Craft a nursery or a daycare.", "item " + B + "nursery " + B + "daycare", "6s emerald*12", "desk", "villagers_in_a_box"),
 Q("market", B + "market_stall", "Market Day", "Craft a market stall.", "item " + B + "market_stall", "7s emerald*16", "nursery", "villagers_in_a_box"),
 Q("healer", B + "healer", "Just a Scratch", "Craft a healer.", "item " + B + "healer", "7s golden_apple*2", "nursery", "villagers_in_a_box"),
 Q("quick", B + "iron_speed_upgrade", "Hurry Up", "Craft a speed upgrade for a box.", "item " + " ".join(B + i + "_speed_upgrade" for i in ("iron", "gold", "diamond", "netherite")), "7s redstone_block*2", "bake ranch", "villagers_in_a_box"),
 Q("fastest", B + "netherite_speed_upgrade", "Overtime", "Craft the netherite speed upgrade.", "item " + B + "netherite_speed_upgrade", "20s emerald_block*4 200x", "quick", "villagers_in_a_box", frame="challenge"),
])

orders = chapter("orders", "Special Delivery", "chest_minecart", "blue", "barrel_top", "People below the clouds need things. Open Orders in this book.", [
 Q("orders_1", "paper", "First Parcel", "Deliver one order.", "fn", "3s paper*8"),
 Q("orders_10", "chest", "Regular Customers", "Deliver 10 orders.", "fn", "8s iron_block*2", "orders_1"),
 Q("orders_25", "barrel", "Word Gets Around", "Deliver 25 orders.", "fn", "14s diamond*6", "orders_10"),
 Q("orders_50", "chest_minecart", "Rush Hour", "Deliver 50 orders.", "fn", "25s diamond_block*2", "orders_25", frame="goal"),
 Q("orders_100", "ender_chest", "The Whole World Knows", "Deliver 100 orders.", "fn", "60s nether_star netherite_ingot*2 400x", "orders_50", frame="challenge"),
])

heavy = chapter("heavy", "Heavy Machines", E + "advanced_crusher", "orange", "iron_block", "Bigger frames, bigger power. More of Energized Power.", [
 Q("crush", E + "crusher", "Stone to Sand", "Craft a crusher. It makes gravel and sand out of cobblestone.", "item " + E + "crusher", "4s cobblestone*64"),
 Q("saw", E + "sawmill", "Six Planks a Log", "Craft a sawmill.", "item " + E + "sawmill", "4s oak_log*32", "crush"),
 Q("alloy", E + "alloy_furnace", "Two Go In, One Comes Out", "Craft an alloy furnace.", "item " + E + "alloy_furnace", "4s " + E + "steel_ingot*4", "crush"),
 Q("belt", E + "item_conveyor_belt", "On the Move", "Craft a conveyor belt.", "item " + E + "item_conveyor_belt", "4s " + E + "item_conveyor_belt*16", "saw"),
 Q("silo", E + "item_silo_tiny", "Room for One Thing", "Craft an item silo. It holds a lot of one item.", "item " + " ".join(E + f"item_silo_{i}" for i in ("tiny", "small", "medium", "large", "giant")), "5s iron_block", "belt"),
 Q("autocraft", E + "auto_crafter", "Hands Free", "Craft an auto crafter.", "item " + E + "auto_crafter", "6s redstone_block*2", "alloy"),
 Q("pump", E + "fluid_pump", "Pull It Up", "Craft a fluid pump.", "item " + E + "fluid_pump", "5s " + E + "fluid_pipe*16", "alloy"),
 Q("tank", E + "fluid_tank_small", "Keep It Wet", "Craft a fluid tank.", "item " + " ".join(E + f"fluid_tank_{i}" for i in ("small", "medium", "large")), "5s glass*32", "pump"),
 Q("lava", E + "stone_liquefier", "Stone Soup", "Craft a stone liquefier. It melts stone into lava.", "item " + E + "stone_liquefier", "6s lava_bucket", "tank"),
 Q("thermal", E + "thermal_generator", "Hot Stuff", "Craft a thermal generator. Lava goes in, power comes out.", "item " + E + "thermal_generator", "7s magma_block*16", "lava"),
 Q("smelter", E + "induction_smelter", "Alloys With a Switch", "Craft an induction smelter.", "item " + E + "induction_smelter", "7s " + E + "advanced_alloy_ingot*2", "autocraft"),
 Q("upgrade", E + "speed_upgrade_module_1", "Tune It Up", "Craft a speed upgrade for a machine.", "item " + " ".join(E + f"speed_upgrade_module_{i}" for i in range(1, 9)), "6s " + E + "basic_upgrade_module*2", "autocraft"),
 Q("energizer", E + "energizer", "A Million Volts", "Craft an energizer. It charges whole alloys.", "item " + E + "energizer", "10s gold_block*2", "smelter"),
 Q("storm", E + "lightning_generator", "Strike Twice", "Craft a lightning generator.", "item " + E + "lightning_generator", "12s lightning_rod*4", "energizer"),
 Q("crystal", E + "crystal_growth_chamber", "Patience, Sold Separately", "Craft a crystal growth chamber.", "item " + E + "crystal_growth_chamber", "10s amethyst_shard*32", "energizer"),
 Q("weather", E + "weather_controller", "Rain Check", "Build a weather controller or a time controller.", "item " + E + "weather_controller " + E + "time_controller", "20s diamond_block 150x", "storm crystal", frame="goal"),
 Q("elite", E + "elite_machine_frame", "The Last Frame", "Craft an elite machine frame.", "item " + E + "elite_machine_frame", "20s netherite_ingot 150x", "crystal", frame="goal"),
 Q("sun7", E + "solar_panel_7", "Second Sun", "Craft the seventh solar panel.", "item " + E + "solar_panel_7", "40s nether_star 300x", "elite", frame="challenge"),
], "energizedpower", group=1)

network2 = chapter("network2", "Beyond the Terminal", A + "quantum_ring", "light_purple", "purple_concrete", "What a network can do once it is awake.", [
 Q("grow", A + "growth_accelerator", "Hurry, Crystal", "Craft a growth accelerator and put it beside budding quartz.", "item " + A + "growth_accelerator", "5s " + A + "certus_quartz_crystal*16"),
 Q("bus", A + "import_bus", "Buses", "Craft an import bus and an export bus.", "all " + A + "import_bus " + A + "export_bus", "5s hopper*4", "grow"),
 Q("storage", A + "storage_bus", "Someone Else's Shelf", "Craft a storage bus. It shows the network what is in a chest, and in a Meta Vault too.", "item " + A + "storage_bus", "6s chest*8", "bus"),
 Q("interface", A + "interface", "Always in Stock", "Craft an interface.", "item " + A + "interface", "6s " + A + "fluix_crystal*8", "bus"),
 Q("cards", A + "speed_card", "Pick a Card", "Craft a speed card.", "item " + " ".join(A + i for i in ("speed_card", "capacity_card", "fuzzy_card", "redstone_card", "crafting_card")), "5s " + A + "basic_card*2", "bus"),
 Q("cpu", A + "crafting_unit", "Room to Think", "Build a crafting computer: a crafting unit and crafting storage.", "all " + A + "crafting_unit " + A + "1k_crafting_storage", "8s " + A + "engineering_processor*4", "interface"),
 Q("patterns", A + "pattern_encoding_terminal", "Teach It Something", "Craft a pattern encoding terminal and write a pattern.", "all " + A + "pattern_encoding_terminal " + A + "crafting_pattern", "8s " + A + "blank_pattern*16", "cpu", frame="goal"),
 Q("fluid", A + "fluid_storage_cell_1k", "Shelves for Water", "Craft a fluid storage cell.", "item " + " ".join(A + f"fluid_storage_cell_{i}" for i in ("1k", "4k", "16k", "64k", "256k")), "6s bucket*4", "storage"),
 Q("portable", A + "portable_item_cell_1k", "Pocket Drawer", "Craft a portable cell.", "item " + " ".join(A + f"portable_item_cell_{i}" for i in ("1k", "4k", "16k", "64k", "256k")), "6s " + A + "energy_cell", "storage"),
 Q("tunnel", A + "me_p2p_tunnel", "A Tunnel in a Cable", "Craft a P2P tunnel.", "item " + " ".join(A + i for i in ("me_p2p_tunnel", "item_p2p_tunnel", "fe_p2p_tunnel", "fluid_p2p_tunnel", "light_p2p_tunnel", "redstone_p2p_tunnel")), "8s " + A + "fluix_smart_cable*8", "cards"),
 Q("condenser", A + "condenser", "Crushed", "Craft a matter condenser and make a singularity in it. Creative Items needs one.", "item " + A + "singularity", "15s " + A + "matter_ball*16", "cpu", frame="goal"),
 Q("ring", A + "quantum_ring", "In Two Places", "Craft a quantum ring and a link chamber.", "all " + A + "quantum_ring " + A + "quantum_link", "20s " + A + "singularity", "condenser tunnel"),
 Q("spatial", A + "spatial_pylon", "Fold the Room", "Craft a spatial pylon and a spatial IO port.", "all " + A + "spatial_pylon " + A + "spatial_io_port", "20s ender_pearl*16", "tunnel"),
 Q("brain", A + "256k_crafting_storage", "It Never Forgets", "Craft 256k crafting storage.", "item " + A + "256k_crafting_storage", "35s diamond_block*4 300x", "patterns", frame="challenge"),
], "ae2_horizon", group=1)

vaults = chapter("vaults", "Meta Vaults", Z + "creative_items", "pink", "purple_glazed_terracotta", "One block that holds everything. This is MetaAE2.", [
 Q("crystal", Z + "meta_crystal", "Something New", "Craft a Meta Crystal from fluix, amethyst and diamond.", "item " + Z + "meta_crystal", "6s " + Z + "meta_crystal*2"),
 Q("core1", Z + "core_1", "A Core", "Craft the first Meta Core.", "item " + Z + "core_1", "6s gold_block", "crystal"),
 Q("vault1", Z + "vault_1", "Eight Shelves", "Craft Meta Vault I. It holds eight kinds of items, 4,096 of each.", "item " + Z + "vault_1", "8s " + Z + "meta_crystal*4", "core1"),
 Q("remote", Z + "remote", "From Over There", "Craft a Meta Remote. Right-click a vault with it, then open the vault from anywhere nearby.", "item " + Z + "remote", "8s ender_pearl*8", "vault1"),
 Q("vault2", Z + "vault_2", "Sixteen Shelves", "Craft Meta Vault II. Right-click an older vault with it to upgrade it with everything inside.", "item " + Z + "vault_2", "12s diamond*8", "vault1"),
 Q("bus", A + "storage_bus", "Best of Both", "Put an ME storage bus against a vault. Now the whole network can use it.", "item " + A + "storage_bus", "8s " + A + "fluix_crystal*16", "vault1"),
 Q("vault3", Z + "vault_3", "A Quarter Million Each", "Craft Meta Vault III: 32 kinds, 262,144 of each.", "item " + Z + "vault_3", "20s diamond_block*2", "vault2", frame="goal"),
 Q("vault4", Z + "vault_4", "Four Million Each", "Craft Meta Vault IV: 64 kinds, 4 million of each.", "item " + Z + "vault_4", "35s netherite_ingot*2 200x", "vault3", frame="goal"),
 Q("heart", Z + "creative_core", "The Creative Core", "Craft the Creative Core from four of the best cores, four singularities and a nether star.", "item " + Z + "creative_core", "40s nether_star 300x", "vault4", frame="goal"),
 Q("creative", Z + "creative_items", "Creative Items", "Craft Creative Items. It holds 128 kinds of items without a limit. Store 25,000 of one kind and that item never runs out again.", "item " + Z + "creative_items", "200s nether_star*4 2000x", "heart", frame="challenge"),
], "ae2_horizon metaae2", group=2)

works = chapter("works", "Meta Machines", Z + "crafter", "aqua", "cyan_concrete", "Put one near a vault and it goes to work.", [
 Q("miner", Z + "miner", "It Digs for You", "Craft a Meta Miner and face it at the one block. What it mines goes straight into the vault.", "item " + Z + "miner", "10s redstone_block*4", frame="goal"),
 Q("card", Z + "speed_card", "Faster", "Craft a Meta Speed Card. A machine takes up to four.", "item " + Z + "speed_card", "6s " + Z + "speed_card", "miner"),
 Q("crafter", Z + "crafter", "Say How Many", "Craft a Meta Crafter. Tell it how many of an item you want, and it makes them, parts and all.", "item " + Z + "crafter", "12s crafting_table " + Z + "meta_crystal*4", "miner", frame="goal"),
 Q("grower", Z + "grower", "A Garden on Its Own", "Craft a Meta Grower. It grows what you pick from one seed in the vault.", "item " + Z + "grower", "10s bone_block*8", "miner"),
 Q("collector", Z + "collector", "Leave Nothing Lying", "Craft a Meta Collector. It picks up every item around it.", "item " + Z + "collector", "8s hopper*4", "card"),
 Q("port", Z + "port", "In and Out Again", "Craft a Meta Port. It fills the block in front of it, or empties it.", "item " + Z + "port", "8s chest*8", "card"),
 Q("fast", Z + "speed_card", "Full Speed", "Have 16 speed cards at once.", "many 16 " + Z + "speed_card", "20s diamond_block", "collector port"),
 Q("all", Z + "crafter", "The Whole Line", "Craft all five Meta machines.", "all " + " ".join(Z + i for i in ("miner", "crafter", "grower", "collector", "port")), "40s netherite_ingot*2 " + Z + "speed_card*8 300x", "crafter grower collector port", frame="challenge"),
], "ae2_horizon metaae2", group=2)

mpower = chapter("mpower", "Meta Power", P_ + "creative_power", "gold", "yellow_concrete", "Power without fuel. This is MetaPower.", [
 Q("g1", P_ + "generator_1", "No Fuel Needed", "Craft Meta Generator I. It feeds every machine that touches it.", "item " + P_ + "generator_1", "6s copper_block*4"),
 Q("battery", P_ + "battery", "Two Billion", "Craft a Meta Battery.", "item " + P_ + "battery", "10s redstone_block*4", "g1"),
 Q("g2", P_ + "generator_2", "Eight Times More", "Craft Meta Generator II.", "item " + P_ + "generator_2", "12s gold_block*2", "g1"),
 Q("g3", P_ + "generator_3", "Hard to Look At", "Craft Meta Generator III.", "item " + P_ + "generator_3", "20s diamond_block", "g2", frame="goal"),
 Q("g4", P_ + "generator_4", "A Small Star", "Craft Meta Generator IV.", "item " + P_ + "generator_4", "40s netherite_ingot 200x", "g3", frame="goal"),
 Q("creative", P_ + "creative_power", "Creative Power", "Craft Creative Power. It never runs dry.", "item " + P_ + "creative_power", "120s nether_star*2 1000x", "g4 battery", frame="challenge"),
], "ae2_horizon metaae2 metapower", group=2)

mgear = chapter("mgear", "Meta Gear", G_ + "meta_chestplate", "purple", "purple_concrete", "Tools and armour that never wear out. This is MetaGear.", [
 Q("magnet", G_ + "meta_magnet", "Come Here", "Craft a Meta Magnet. Items fly to you from ten blocks away.", "item " + G_ + "meta_magnet", "8s redstone_block*2"),
 Q("drill", G_ + "meta_drill", "Three by Three", "Craft a Meta Drill. Right-click switches between nine blocks and one.", "item " + G_ + "meta_drill", "15s diamond*8", "magnet", frame="goal"),
 Q("blade", G_ + "meta_blade", "One Swing", "Craft a Meta Blade.", "item " + G_ + "meta_blade", "15s experience_bottle*32", "magnet"),
 Q("boots", G_ + "meta_boots", "Soft Shoes", "Craft Meta Boots. No fall hurts any more.", "item " + G_ + "meta_boots", "15s feather*32", "drill"),
 Q("legs", G_ + "meta_leggings", "Run", "Craft Meta Leggings.", "item " + G_ + "meta_leggings", "15s sugar*32", "drill"),
 Q("helmet", G_ + "meta_helmet", "Eyes Open", "Craft a Meta Helmet. You see in the dark and breathe under water.", "item " + G_ + "meta_helmet", "15s glowstone*16", "blade"),
 Q("chest", G_ + "meta_chestplate", "Up", "Craft a Meta Chestplate, and fly.", "item " + G_ + "meta_chestplate", "30s firework_rocket*64", "helmet legs boots", frame="goal"),
 Q("set", G_ + "meta_helmet", "Fully Dressed", "Wear all four pieces. You never get hungry, and you take 40% less damage.", "all " + " ".join(G_ + i for i in ("meta_helmet", "meta_chestplate", "meta_leggings", "meta_boots")), "80s nether_star 800x", "chest", frame="challenge"),
], "ae2_horizon metaae2 metagear", group=2)

blades = chapter("blades", "Blades and Bows", "diamond_sword", "red", "red_nether_bricks", "Some visitors don't knock.", [
 Q("zombie", "rotten_flesh", "It Moaned First", "Defeat a zombie.", "kill zombie husk drowned", "2s iron_sword"),
 Q("shield", "shield", "Behind the Board", "Craft a shield.", "item shield", "2s iron_ingot*4", "zombie"),
 Q("bones", "bone", "Rattled", "Defeat a skeleton.", "kill skeleton stray bogged", "2s arrow*24", "zombie"),
 Q("bow", "bow", "Keep Your Distance", "Craft a bow.", "item bow", "3s arrow*32", "bones"),
 Q("boom", "gunpowder", "Don't Let It Hiss", "Defeat a creeper.", "kill creeper", "3s tnt*2", "bones"),
 Q("witch", "glass_bottle", "Bad Medicine", "Defeat a witch.", "kill witch", "5s glowstone_dust*12", "boom"),
 Q("crossbow", "crossbow", "Click, Clack", "Craft a crossbow.", "item crossbow", "4s spectral_arrow*16", "bow"),
 Q("armor", "diamond_chestplate", "Blue From Head to Toe", "Have a full set of diamond armour.", "all diamond_helmet diamond_chestplate diamond_leggings diamond_boots", "15s diamond*12", "shield", frame="goal"),
 Q("ender", "ender_pearl", "Don't Look Up", "Defeat an enderman.", "kill enderman", "5s ender_pearl*4", "witch"),
 Q("breeze", "breeze_rod", "A Gust of Something", "Defeat a breeze.", "kill breeze", "8s wind_charge*12", "ender"),
 Q("mace", "mace", "From a Great Height", "Craft a mace.", "item mace", "12s wind_charge*32", "breeze", frame="goal"),
 Q("trident", "trident", "It Comes Back", "Get a trident.", "item trident", "8s prismarine_crystals*16", "crossbow"),
 Q("nether", "netherite_sword", "Black Steel", "Upgrade a sword to netherite.", "item netherite_sword", "15s netherite_scrap*2", "armor"),
 Q("warden", "sculk_catalyst", "You Were Told to Be Quiet", "Defeat a warden.", "kill warden", "50s enchanted_golden_apple*2 500x", "mace nether", frame="challenge"),
], group=3)

more("miners",
 Q("gold", M + "gold_structure", "Golden Frame", "Craft gold structure blocks for a stronger miner.", "item " + M + "gold_structure", "8s gold_block*2", "speed"),
 Q("strong", N + "strength_upgrade", "Heavy Hands", "Craft a strength upgrade.", "item " + N + "strength_upgrade", "8s iron_block*4", "speed"),
 Q("anything", C + "cable_universal_t1", "One Cable for All", "Craft a universal cable. It moves items, fluids and power at once.", "item " + " ".join(C + f"cable_universal_t{i}" for i in (1, 2, 3, 4)), "10s redstone_block*4", "energy cable"),
 Q("netherite", M + "netherite_structure", "The Tall Tower", "Craft netherite structure blocks.", "item " + M + "netherite_structure", "25s netherite_ingot*2 200x", "gold", frame="goal"))
more("storage",
 Q("external", R + "almacenamiento_externo", "Look in There, Too", "Craft an external storage. It adds a chest to the network.", "item " + R + "almacenamiento_externo", "6s chest*8", "inout"),
 Q("patterns", R + "panel_patrones", "Write It Down", "Craft a pattern grid.", "item " + R + "panel_patrones", "8s " + R + "patron*8", "craft"),
 Q("build", R + "constructor_red", "Build and Break", "Craft a constructor and a destructor.", "all " + R + "constructor_red " + R + "destructor_red", "8s diamond*2", "inout"))
more("tables",
 Q("compressor", X + "compressor", "Squeeze", "Craft a compressor. It presses thousands of items into one singularity.", "item " + X + "compressor", "12s redstone_block*8", "advanced"),
 Q("ender", X + "ender_ingot", "Pearls in a Bar", "Craft an ender ingot.", "item " + X + "ender_ingot", "6s ender_pearl*8", "basic"),
 Q("auto", X + "basic_auto_table", "Table, Do It Yourself", "Craft an automatic table.", "item " + " ".join(X + i + "_auto_table" for i in ("basic", "advanced", "elite", "ultimate")), "10s gold_block*2", "advanced"),
 Q("handheld", X + "handheld_table", "Table in Your Pocket", "Craft a handheld table.", "item " + X + "handheld_table", "4s oak_planks*32", "basic"))
more("metal",
 Q("smith", "smithing_table", "Fit for a Smith", "Craft a smithing table and a blast furnace.", "all smithing_table blast_furnace", "4s iron_ingot*8", "pick"),
 Q("rail", "rail", "On Track", "Craft rails and a minecart.", "all rail minecart", "4s powered_rail*8", "iron"),
 Q("copper", "copper_ingot", "Green With Age", "Collect 64 copper ingots.", "many 64 copper_ingot", "4s copper_block*4", "iron"))
more("home",
 Q("sheep", "shears", "A Quick Trim", "Craft shears.", "item shears", "2s white_wool*8", "sleep"),
 Q("map", "campfire", "Around the Fire", "Craft a campfire.", "item campfire soul_campfire", "3s cooked_beef*8", "sleep"),
 Q("music", "jukebox", "Turn It Up", "Craft a jukebox.", "item jukebox", "5s music_disc_cat", "map"),
 Q("axolotl", "axolotl_bucket", "Smiling in a Bucket", "Catch an axolotl.", "item axolotl_bucket", "5s tropical_fish_bucket*2", "fish"))
more("beyond",
 Q("piglin", "gold_ingot", "They Like Shiny Things", "Get crying obsidian. Piglins trade it for gold.", "item crying_obsidian", "5s gold_ingot*16", "nether"),
 Q("chorus", "chorus_fruit", "It Moves You", "Grow a chorus plant and pick its fruit.", "item chorus_fruit", "5s chorus_flower*2", "end"),
 Q("crystal", "end_crystal", "Handle With Care", "Craft an end crystal.", "item end_crystal", "8s ghast_tear*2", "chorus"))
more("deep",
 Q("hammer", D + "infernium_sword", "Too Hot to Hold", "Craft an infernium sword.", "item " + D + "infernium_sword", "10s blaze_rod*16", "infernium"),
 Q("best", D + "voidium_pickaxe", "Through Anything", "Craft a voidium pickaxe.", "item " + D + "voidium_pickaxe", "15s diamond_block*2", "voidium"))

from quests_103 import *
from quests_103 import B as BE
SIDE = {"power": 1, "metal": 1, "storage": 1, "network": 1, "tables": 1, "miners": 1, "beyond": 3, "deep": 3, "trials": 3, "seed": 0, "roots": 0, "home": 0}
for i, g in SIDE.items(): old[i]["group"] = g
for c in (old["home"], old["metal"], garden, build, near, works, old["beyond"]): c["flow"] = "both"
old["orders"] = orders
CHAPTERS = [journey, old["roots"], old["home"], garden, build, near, orders, old["seed"], old["metal"], old["power"], heavy, old["storage"], old["network"], network2, old["tables"], old["miners"],
            vaults, works, mpower, mgear, bees, metab, mseeds, mbig, relics, mkeep, blades, islands, old["beyond"], old["deep"], old["trials"], legend]
assert set(old) - {"alchemy"} <= {c["id"] for c in CHAPTERS}
at = {p["id"]: n for n, p in enumerate(PHASES)}
UPGRADES = [(*u[:4], {"bloom": at["quarry"], "twins": at["ember"]}.get(u[0], 0), u[5]) for u in UPGRADES]
TRIALS = [(t[0], t[1], at[o], *t[3:]) for t, o in zip(TRIALS, ("quarry", "dunes", "geode", "starfall", "starforge", "abyss", "prism", "wildseed", "wildseed", "wildseed"))]

# (item, how many, price, phase that opens it, mod)
s = at["starfall"]
SHOP = SHOP + [
 ("parts", "Machine parts", "redstone", [("iron_block", 4, 8), ("gold_block", 4, 14), ("redstone_block", 4, 6), ("diamond", 8, 24, at["geode"]), ("quartz_block", 16, 10, at["foundry"]), ("netherite_scrap", 4, 40, at["starforge"]),
   (E + "basic_machine_frame", 2, 12, at["foundry"], "energizedpower"), (E + "copper_cable", 32, 8, at["foundry"], "energizedpower"), (E + "hardened_machine_frame", 1, 18, at["geode"], "energizedpower"), (E + "advanced_machine_frame", 1, 45, s, "energizedpower"),
   (R + "carcasa_maquina", 2, 14, at["geode"], "refined_storage_horizon"), (V + "steel_ingot", 16, 10, at["foundry"], "vastores")]),
 ("meta", "Meta and quartz", Z + "meta_crystal", [(A + "certus_quartz_crystal", 32, 12, s, "ae2_horizon"), (A + "fluix_crystal", 16, 14, s, "ae2_horizon"), (A + "mysterious_cube", 1, 25, s, "ae2_horizon"), (A + "flawless_budding_quartz", 1, 60, s, "ae2_horizon"),
   (A + "sky_stone_block", 32, 8, s, "ae2_horizon"), (A + "singularity", 1, 80, at["starforge"], "ae2_horizon"), (Z + "meta_crystal", 4, 30, s, "ae2_horizon metaae2"), (Z + "core_1", 1, 35, at["hush"], "ae2_horizon metaae2"), (Z + "core_2", 1, 80, at["starforge"], "ae2_horizon metaae2"), (Z + "speed_card", 2, 30, at["hush"], "ae2_horizon metaae2")]),
 ("wild", "Bees, seeds and relics", BE + "bee_jar", [(BE + "bee_jar", 2, 6, at["grove"], "metabees"), (BE + "meadow_nest", 1, 12, at["grove"], "metabees"), (BE + "timber_nest", 1, 14, at["quarry"], "metabees"), (BE + "iron_nest", 1, 24, at["foundry"], "metabees"), (BE + "copper_nest", 1, 20, at["foundry"], "metabees"), (BE + "honey_drop", 16, 8, at["quarry"], "metabees"),
   (MS + "essence_1", 4, 14, s, "ae2_horizon metaae2 metaseeds"), (MS + "essence_2", 4, 30, at["hush"], "ae2_horizon metaae2 metaseeds"), (MM + "meta_frame", 4, 24, s, "ae2_horizon metaae2 metamachines"), (MO + "mob_net", 2, 8, at["foundry"], "metamobs"),
   (AP + "gem_dust", 8, 16, at["frostline"], "apotheosis"), (AP + "timeworn_fabric", 4, 14, at["frostline"], "apotheosis"), (AP + "luminous_crystal_shard", 2, 30, at["ember"], "apotheosis"), (AP + "arcane_sands", 2, 60, at["starforge"], "apotheosis")]),
]

# (item, how many, seeds, from which phase on, mod)
def due(phase, *offers): return [(i, n, pay, at[phase]) for i, n, pay in offers]
ORDERS = (due("meadow", ("cobblestone", 64, 2), ("oak_log", 32, 2), ("bread", 16, 3), ("dirt", 64, 2), ("wheat", 32, 3), ("torch", 48, 2), ("apple", 8, 2), ("oak_planks", 64, 2), ("pumpkin", 8, 3))
 + due("grove", ("white_wool", 16, 3), ("honeycomb", 8, 4), ("birch_log", 32, 2), ("bamboo", 48, 3), ("sugar_cane", 32, 3), ("egg", 16, 3))
 + due("quarry", ("coal", 32, 3), ("stone_bricks", 64, 3), ("iron_ingot", 16, 4), ("copper_ingot", 32, 4), ("cooked_beef", 16, 4), ("glass", 32, 3))
 + due("foundry", ("redstone", 48, 4), ("gold_ingot", 12, 5), ("bricks", 32, 4), ("rail", 32, 4), ("hopper", 4, 5), ("piston", 8, 5))
 + due("tides", ("dried_kelp_block", 8, 4), ("prismarine", 24, 4), ("cooked_salmon", 16, 5), ("sea_lantern", 6, 5)) + due("dunes", ("cactus", 24, 4), ("tnt", 6, 6), ("sandstone", 48, 3), ("arrow", 64, 4))
 + due("frostline", ("packed_ice", 32, 4), ("emerald", 12, 6), ("pumpkin_pie", 12, 6), ("leather", 16, 5)) + due("lush", ("glow_berries", 24, 5), ("lantern", 16, 5), ("honey_bottle", 8, 6), ("slime_ball", 16, 6))
 + due("geode", ("diamond", 6, 8), ("lapis_lazuli", 32, 6), ("amethyst_shard", 48, 6), ("bookshelf", 8, 7), ("golden_carrot", 24, 7)) + due("ember", ("quartz", 64, 7), ("glowstone", 16, 7), ("blaze_rod", 8, 9), ("nether_bricks", 48, 6), ("magma_cream", 8, 8))
 + due("starfall", ("ender_pearl", 12, 9), ("obsidian", 24, 8), ("experience_bottle", 16, 9)) + due("hollow", ("end_stone_bricks", 48, 9), ("purpur_block", 48, 9), ("shulker_shell", 4, 12)) + due("starforge", ("netherite_scrap", 4, 15), ("diamond_block", 3, 18), ("golden_apple", 6, 14))
 + [(V + "bronze_ingot", 16, 6, at["foundry"], "vastores"), (V + "steel_ingot", 16, 7, at["dunes"], "vastores"), (E + "silicon", 24, 6, at["foundry"], "energizedpower"), (E + "steel_plate", 12, 8, at["dunes"], "energizedpower"), (S + "ruby", 6, 8, at["geode"], "silentgems"),
    (A + "certus_quartz_crystal", 32, 8, s, "ae2_horizon"), (A + "logic_processor", 8, 10, s, "ae2_horizon"), (A + "fluix_crystal", 16, 9, s, "ae2_horizon"), (R + "cable_red", 24, 8, at["geode"], "refined_storage_horizon"), (Z + "meta_crystal", 6, 20, at["starforge"], "ae2_horizon metaae2"),
    (BE + "honey_drop", 24, 6, at["quarry"], "metabees"), (BE + "meadow_comb", 8, 5, at["quarry"], "metabees"), (BE + "iron_comb", 8, 7, at["foundry"], "metabees"), (BE + "copper_comb", 8, 6, at["foundry"], "metabees"), (BE + "gold_comb", 8, 10, at["frostline"], "metabees"), (BE + "amethyst_comb", 8, 12, at["ember"], "metabees"), (BE + "diamond_comb", 4, 16, s, "metabees"),
    (MS + "iron_petal", 32, 8, at["hush"], "ae2_horizon metaae2 metaseeds"), (MS + "gold_petal", 24, 12, at["hollow"], "ae2_horizon metaae2 metaseeds"), (MS + "diamond_petal", 16, 20, at["starforge"], "ae2_horizon metaae2 metaseeds"), (AP + "mysterious_scrap_metal", 12, 6, at["tides"], "apotheosis"), (AP + "gem_dust", 8, 9, at["geode"], "apotheosis")])

# milestones let the player choose one of three things
PICK = {
 "journey/quarry": "torch*48|iron_ingot*8|cooked_beef*16", "journey/geode": "diamond*4|emerald*16|amethyst_block*16", "journey/starfall": "quartz*48|ender_pearl*12|blaze_rod*8",
 "journey/starforge": "netherite_scrap*4|gold_block*6|obsidian*48", "roots/count_100": "iron_ingot*8|coal*32|oak_log*64", "garden/apple": "golden_apple*3|golden_carrot*24|honey_bottle*12",
 "seed/twin": "golden_carrot*24|diamond*6|experience_bottle*32", "metal/netherite": "gold_block*3|diamond_block|ancient_debris*2", "power/matrix": "diamond_block*2|redstone_block*24|gold_block*6",
 "orders/orders_50": "diamond_block*3|emerald_block*8|lapis_block*16", "blades/armor": "diamond*16|golden_apple*6|totem_of_undying", "blades/mace": "wind_charge*48|breeze_rod*8|heavy_core",
 "beyond/elytra": "firework_rocket*64|phantom_membrane*8|shulker_shell*4", "vaults/vault3": "diamond_block*3|quartz_block*48|ender_pearl*32", "works/miner": "redstone_block*12|diamond*8|gold_block*4",
 "mpower/g3": "diamond_block*2|copper_block*32|lapis_block*16",
}
for c in CHAPTERS:
    for q in c["quests"]:
        pick = PICK.pop(f"{c['id']}/{q['id']}", None)
        if pick: q["reward"] = " ".join([w for w in q["reward"].split() if re.fullmatch(r"\d+[sx]", w)] + [pick])
assert not PICK, PICK
