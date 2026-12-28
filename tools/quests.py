"""The quest book: chapters, shop, upgrades and trials. build.py turns this into the mod's data files.

A quest: (id, icon, title, what to do, how it counts, reward, parent, mod or None)
How it counts:  item a b    have any of these          many 32 a    have that many
                all a b     have each of these once    kill a b     kill any of these
                dim a       travel there               place a b    place any of these
                on x        the game's own trigger x   data a key   an item another mod marks with key
                fn          a function of this mod grants it
Reward: "3s" seeds, "20x" experience, then items as id*count (minecraft: is the default).
"""
V = "vastores:"; S = "silentgems:"; E = "energizedpower:"; R = "refined_storage_horizon:"; X = "extendedcrafting:"; A = "ae2:"; D = "vastdepths:"; T = "transmuta:"; N = "infinity_nexus_core:"; M = "infinity_nexus_miner:"; C = "infinity_nexus_cables:"; B = "villagers_in_a_box:"
GEMS = " ".join(S + i for i in "alexandrite aquamarine heliodor turquoise garnet iolite opal topaz ruby sapphire peridot citrine moldavite carnelian black_diamond tanzanite kyanite rose_quartz pearl white_diamond ammolite".split())
def Q(id, icon, title, text, done, reward, parent="", mod=None, frame="task", opt=False, shape=None, at=None): return dict(id=id, icon=icon, title=title, text=text, done=done, reward=reward, parent=parent, mod=mod, frame=frame, opt=opt, shape=shape, at=at)
def chapter(id, name, icon, color, back, line, quests, mod=None, group=0, flow="right"): return dict(id=id, name=name, icon=icon, color=color, back=back, line=line, quests=quests, mod=mod, group=group, flow=flow)
GROUPS = ["The island", "Machines", "Magic and metal", "Far away"]

CHAPTERS = [
chapter("roots", "First Roots", "oak_sapling", "green", "moss_block", "Everything starts with the first block you break.", [
 Q("wood", "oak_log", "First Wood", "Mine the block until it gives you a log.", "item #minecraft:logs", "2s apple*3"),
 Q("table", "crafting_table", "Four Planks", "Craft a crafting table.", "item crafting_table", "2s oak_planks*16", "wood"),
 Q("gift", "chest", "A Gift Already?", "Break ten blocks. The block turns into a chest at the start of a phase and halfway through it.", "fn", "3s bread*4", "wood"),
 Q("cobble", "cobblestone", "Endless Stone", "Put the lava and the melted ice in a small channel so they meet, and mine what they make.", "item cobblestone", "3s torch*16", "gift"),
 Q("room", "cobblestone_slab", "Room to Stand", "Make 32 slabs and widen your island. Slabs in the lower half also keep monsters from appearing.", "many 32 cobblestone_slab smooth_stone_slab oak_slab birch_slab stone_slab", "4s dirt*16", "cobble"),
 Q("tree", "birch_sapling", "Plant a Tree", "Plant a sapling on dirt, so you never run out of wood.", "place oak_sapling birch_sapling spruce_sapling jungle_sapling acacia_sapling cherry_sapling dark_oak_sapling mangrove_propagule pale_oak_sapling", "3s bone_meal*12", "table"),
 Q("bread", "bread", "Grown, Not Found", "Grow wheat and bake bread.", "item bread", "3s wheat_seeds*8 bone_meal*6", "tree"),
 Q("light", "torch", "No Dark Corners", "Make torches or lanterns. Monsters only appear in the dark.", "item torch lantern soul_torch", "2s coal*6", "cobble"),
 Q("store", "barrel", "Tidy Up", "Craft a chest or a barrel.", "item chest barrel", "2s oak_log*8", "table"),
 Q("caught", "feather", "Look Down Less", "Fall off the island. The block pulls you back up, but it costs a few hearts.", "fn", "3s cooked_chicken*4", "gift"),
 Q("count_100", "stone_pickaxe", "One Hundred Times", "Mine the block 100 times. Everyone in the world helps.", "fn", "6s iron_ingot*6 50x", "gift", frame="goal"),
]),
chapter("home", "Home in the Sky", "white_bed", "yellow", "oak_planks", "An island is nicer with company.", [
 Q("sleep", "red_bed", "Good Night", "Sleep in a bed. Wool comes from the sheep that hop onto the block.", "on slept_in_bed", "3s white_wool*6"),
 Q("breed", "wheat", "Two by Two", "Breed two animals.", "on bred_animals", "4s wheat*16", "sleep"),
 Q("fish", "fishing_rod", "Something Bit", "Fish in the void. A pool of two by two blocks is enough water.", "on fishing_rod_hooked", "4s cooked_salmon*6", "sleep"),
 Q("friend", "bone", "A Friend Up Here", "Tame a wolf, a cat, a parrot or a horse.", "on tame_animal", "4s name_tag lead*2", "breed"),
 Q("cake", "cake", "Something to Celebrate", "Bake a cake.", "item cake", "5s golden_carrot*4", "breed"),
 Q("honey", "honeycomb", "Sweet Work", "Collect honey in a bottle, or take honeycomb with shears. A campfire under the hive keeps the bees calm.", "item honey_bottle honeycomb", "4s flower_pot*3 honey_bottle*2", "friend"),
 Q("trade", "emerald", "Open for Business", "Trade with a villager. Two of them arrive in the second Frostline chest.", "on villager_trade", "5s emerald*8", "sleep"),
 Q("boxed", "villagers_in_a_box:villager_box", "Neighbour to Go", "Carry a villager in a box.", "item " + B + "villager_box", "4s emerald*4", "trade", "villagers_in_a_box"),
 Q("post", "villagers_in_a_box:trading_post", "A Shop of Their Own", "Craft a trading post for a villager.", "item " + B + "trading_post", "5s lectern emerald*6", "boxed", "villagers_in_a_box"),
 Q("golem", "villagers_in_a_box:iron_farm", "Iron While You Wait", "Build an iron farm that fits in one block.", "item " + B + "iron_farm", "8s iron_block*2", "post", "villagers_in_a_box"),
 Q("lamp", "simplylight:illuminant_block", "Bright Idea", "Make a lamp from Simply Light.", "item simplylight:illuminant_block simplylight:illuminant_panel simplylight:rodlamp simplylight:illuminant_slab", "3s glowstone*4", "sleep", "simplylight"),
 Q("door", "oak_door", "A Proper Door", "Hang a door. Macaw's Doors adds 239 more kinds.", "item #minecraft:doors", "3s glass*16", "sleep"),
]),
chapter("metal", "Stone and Metal", "iron_pickaxe", "white", "stone", "Better tools, more ore, stranger alloys.", [
 Q("iron", "iron_ingot", "First Metal", "Smelt or find iron.", "item iron_ingot", "3s coal*12"),
 Q("bucket", "water_bucket", "Carry the Sea", "Fill a bucket with water.", "item water_bucket", "3s bucket*2", "iron"),
 Q("pick", "iron_pickaxe", "Bites Deeper", "Craft an iron pickaxe. Gold, redstone, gems and diamond need one.", "item iron_pickaxe", "3s iron_ingot*4", "iron"),
 Q("hammer", V + "ore_hammer", "Twice the Metal", "Craft an ore hammer. With a raw metal it makes dust, and you get more out of every ore.", "item " + V + "ore_hammer", "4s raw_iron*12", "iron", "vastores"),
 Q("metals", V + "tin_ingot", "New Metals", "Get tin, lead, zinc, aluminum, nickel or silver.", "item " + " ".join(V + i + "_ingot" for i in "tin lead zinc aluminum nickel silver".split()), "4s copper_ingot*16", "hammer", "vastores"),
 Q("alloy", V + "bronze_ingot", "Better Together", "Make an alloy: bronze, brass, invar, electrum or constantan. JEI shows what goes in.", "item " + " ".join(V + i + "_ingot" for i in "bronze brass invar electrum constantan".split()), "5s " + V + "tin_ingot*8", "metals", "vastores"),
 Q("steel", V + "steel_ingot", "Stronger Than Iron", "Make steel. Many machines ask for it.", "item " + V + "steel_ingot", "5s " + V + "steel_ingot*4", "alloy", "vastores"),
 Q("diamond", "diamond", "Worth the Wait", "Get a diamond.", "item diamond", "5s lapis_lazuli*12 40x", "pick"),
 Q("enchant", "enchanting_table", "Words on Steel", "Enchant something. The second Geode chest holds an enchanting table.", "on enchanted_item", "5s experience_bottle*12", "diamond"),
 Q("gem", S + "ruby", "Every Colour", "Get one of the 21 gems from Silent's Gems.", "item " + GEMS, "5s emerald*4", "diamond", "silentgems"),
 Q("anvil", "anvil", "Put to the Hammer", "Craft an anvil.", "item anvil", "4s iron_block", "pick"),
 Q("netherite", "netherite_ingot", "Forged by One Block", "Get a netherite ingot. Ancient debris appears in Ember and later.", "item netherite_ingot", "10s gold_block*2 100x", "diamond", frame="goal"),
]),
chapter("power", "Power", E + "crusher", "red", "copper_block", "Machines for everything. All of this is Energized Power.", [
 Q("silicon", E + "silicon", "Not Just Sand", "Smelt quartz into silicon.", "item " + E + "silicon", "3s quartz*12"),
 Q("frame", E + "basic_machine_frame", "The Empty Box", "Craft a basic machine frame. Every machine starts with one.", "item " + E + "basic_machine_frame", "4s " + E + "silicon*8", "silicon"),
 Q("coal", E + "coal_engine", "Up in Smoke", "Craft a coal engine, your first source of power.", "item " + E + "coal_engine", "4s coal_block*2", "frame"),
 Q("wire", E + "copper_cable", "Joined Up", "Craft copper cable to carry the power.", "item " + E + "copper_cable", "3s " + E + "cable_insulator*16", "coal"),
 Q("dust", E + "pulverizer", "It Hums", "Craft a pulverizer. It turns raw metal into more dust than your hammer does.", "item " + E + "pulverizer", "5s raw_iron_block", "coal"),
 Q("press", E + "metal_press", "Flat, Bent and Round", "Craft a metal press for plates, gears, rods and wires.", "item " + E + "metal_press", "5s iron_block", "dust"),
 Q("sun", E + "solar_panel_1", "Free Light, Free Power", "Craft a solar panel. Nothing blocks the sun up here.", "item " + " ".join(E + f"solar_panel_{i}" for i in range(1, 7)), "5s glass_pane*24", "coal"),
 Q("store", E + "battery_box", "For a Rainy Day", "Craft a battery box to store power.", "item " + E + "battery_box", "6s redstone_block*2", "sun"),
 Q("hard", E + "hardened_machine_frame", "Harder", "Craft a hardened machine frame.", "item " + E + "hardened_machine_frame", "6s " + V + "steel_ingot*6", "press"),
 Q("plants", E + "plant_growth_chamber", "A Garden in a Box", "Craft a plant growth chamber. It grows crops, flowers and trees with power.", "item " + E + "plant_growth_chamber", "6s bone_block*4", "press"),
 Q("assemble", E + "assembling_machine", "Some Assembly Required", "Craft an assembling machine.", "item " + E + "assembling_machine", "7s " + E + "basic_circuit*4", "hard"),
 Q("charged", E + "energized_copper_ingot", "Charged Metal", "Charge a copper ingot until it becomes energized copper.", "item " + E + "energized_copper_ingot", "8s copper_block*4", "assemble"),
 Q("advanced", E + "advanced_machine_frame", "Advanced", "Craft an advanced machine frame.", "item " + E + "advanced_machine_frame", "10s diamond*4", "charged"),
 Q("matrix", E + "energized_crystal_matrix", "Bottled Lightning", "Make an energized crystal matrix.", "item " + E + "energized_crystal_matrix", "15s diamond_block 100x", "advanced", frame="goal"),
 Q("teleport", E + "teleporter", "Skip the Walk", "Build a teleporter.", "item " + E + "teleporter", "20s ender_pearl*16 200x", "matrix", frame="challenge"),
], "energizedpower"),
chapter("storage", "Refined Storage", R + "drive_almacen", "aqua", "light_blue_concrete", "One screen for all your chests.", [
 Q("enriched", R + "hierro_enriquecido", "A Little Quartz", "Craft quartz enriched iron.", "item " + R + "hierro_enriquecido", "3s quartz*12"),
 Q("casing", R + "carcasa_maquina", "Casing the Place", "Craft a machine casing.", "item " + R + "carcasa_maquina", "3s glass*16", "enriched"),
 Q("cable", R + "cable_red", "Line It Up", "Craft network cable.", "item " + R + "cable_red", "3s redstone*16", "enriched"),
 Q("controller", R + "controlador_red", "One Block, One Network", "Craft a controller, the heart of the network. It needs power.", "item " + R + "controlador_red", "6s " + R + "cable_red*16", "casing"),
 Q("drive", R + "drive_almacen", "Room for Disks", "Craft a disk drive.", "item " + R + "drive_almacen", "5s " + R + "carcasa_disco*2", "controller"),
 Q("disk", R + "disco_1k", "A Thousand Things", "Craft a storage disk and put it in the drive.", "item " + " ".join(R + f"disco_{k}" for k in ("1k", "4k", "16k", "64k")), "5s " + R + "silicio*12", "drive"),
 Q("grid", R + "panel_almacen_1", "Where Did I Put It", "Craft a grid to see and search everything you own.", "item " + R + "panel_almacen_1", "5s glowstone_dust*16", "drive"),
 Q("craft", R + "panel_crafteo", "Craft From Anywhere", "Turn the grid into a crafting grid.", "item " + R + "panel_crafteo", "6s diamond*2", "grid"),
 Q("inout", R + "importador", "In and Out", "Craft an importer and an exporter.", "all " + R + "importador " + R + "exportador", "6s hopper*4", "grid"),
 Q("auto", R + "autocrafteador", "It Makes the Parts", "Craft an autocrafter. Give it a pattern and it crafts for you.", "item " + R + "autocrafteador", "10s " + R + "patron*8", "craft", frame="goal"),
 Q("wireless", R + "terminal_inalambrico", "In Your Pocket", "Craft a wireless grid.", "item " + R + "terminal_inalambrico", "10s ender_pearl*8", "craft"),
 Q("big", R + "disco_64k", "Never Full Again", "Craft a 64k storage disk.", "item " + R + "disco_64k", "15s diamond_block 100x", "disk", frame="challenge"),
], "refined_storage_horizon"),
chapter("network", "Applied Energistics", A + "controller", "light_purple", "amethyst_block", "Quartz that thinks. The parts arrive in Starfall.", [
 Q("certus", A + "certus_quartz_crystal", "Another Kind of Quartz", "Get certus quartz. Starfall brings quartz blocks, and budding quartz that grows more.", "item " + A + "certus_quartz_crystal", "3s quartz*16"),
 Q("charger", A + "charger", "Plug It In", "Craft a charger. A crank works until you have power.", "item " + A + "charger", "3s " + A + "crank", "certus"),
 Q("charged", A + "charged_certus_quartz_crystal", "It Glows Now", "Charge a certus quartz crystal.", "item " + A + "charged_certus_quartz_crystal", "4s redstone*16", "charger"),
 Q("fluix", A + "fluix_crystal", "Just Add Water", "Drop charged certus quartz, redstone and nether quartz into water together.", "item " + A + "fluix_crystal", "5s " + A + "certus_quartz_crystal*8", "charged"),
 Q("press", A + "logic_processor_press", "The Mysterious Cube", "Break the mysterious cube from the first Starfall chest. It holds all four presses.", "all " + " ".join(A + i for i in ("logic_processor_press", "calculation_processor_press", "engineering_processor_press", "silicon_press")), "5s " + A + "sky_stone_block*16", "certus"),
 Q("inscriber", A + "inscriber", "Fine Print", "Craft an inscriber. It prints circuits with the presses.", "item " + A + "inscriber", "4s " + A + "silicon*8", "press"),
 Q("chips", A + "logic_processor", "Three Small Brains", "Make a logic, a calculation and an engineering processor.", "all " + " ".join(A + i for i in ("logic_processor", "calculation_processor", "engineering_processor")), "7s gold_ingot*8 diamond*2", "inscriber"),
 Q("power", A + "energy_acceptor", "Feed the Network", "Craft an energy acceptor, so your generators can power the network.", "item " + A + "energy_acceptor", "4s " + A + "quartz_glass*8", "fluix"),
 Q("drive", A + "drive", "Drawers of Light", "Craft a drive and a storage cell.", "all " + A + "drive " + A + "item_storage_cell_1k", "6s " + A + "fluix_glass_cable*16", "chips"),
 Q("terminal", A + "crafting_terminal", "One Screen, Everything", "Craft a crafting terminal.", "item " + A + "crafting_terminal", "6s " + A + "fluix_crystal*8", "drive"),
 Q("controller", A + "controller", "Channels", "Craft a controller. Without one, a network has only eight channels.", "item " + A + "controller", "8s " + A + "smooth_sky_stone_block*8", "drive"),
 Q("pattern", A + "pattern_provider", "It Crafts Itself", "Craft a pattern provider and a molecular assembler.", "all " + A + "pattern_provider " + A + "molecular_assembler", "12s " + A + "blank_pattern*12", "controller", frame="goal"),
 Q("wireless", A + "wireless_crafting_terminal", "No Strings Attached", "Craft a wireless crafting terminal.", "item " + A + "wireless_crafting_terminal", "12s ender_pearl*12", "terminal"),
 Q("huge", A + "item_storage_cell_256k", "A Quarter Million", "Craft a 256k storage cell.", "item " + A + "item_storage_cell_256k", "25s diamond_block*2 200x", "pattern", frame="challenge"),
], "ae2_horizon"),
chapter("tables", "Bigger Tables", X + "ultimate_table", "gold", "gold_block", "Three by three was only the beginning.", [
 Q("black", X + "black_iron_ingot", "Paint It Black", "Craft a black iron ingot from iron and black dye.", "item " + X + "black_iron_ingot", "3s ink_sac*6"),
 Q("glow", X + "luminessence", "Bright Dust", "Craft luminessence.", "item " + X + "luminessence", "3s gunpowder*6 glowstone_dust*8", "black"),
 Q("basic", X + "basic_table", "A Better Table", "Craft the basic crafting table.", "item " + X + "basic_table", "4s " + X + "black_iron_ingot*8", "glow"),
 Q("advanced", X + "advanced_table", "Five by Five", "Craft the advanced crafting table.", "item " + X + "advanced_table", "6s gold_block", "basic"),
 Q("elite", X + "elite_table", "Seven by Seven", "Craft the elite crafting table.", "item " + X + "elite_table", "8s diamond*8", "advanced"),
 Q("crystal", X + "crystaltine_ingot", "Starlight in a Bar", "Craft crystaltine ingots at the elite table.", "item " + X + "crystaltine_ingot", "10s nether_star", "elite"),
 Q("ultimate", X + "ultimate_table", "Nine by Nine", "Craft the ultimate crafting table.", "item " + X + "ultimate_table", "15s emerald_block*2 100x", "elite", frame="goal"),
 Q("ingot", X + "the_ultimate_ingot", "Nothing Left to Smelt", "Craft the Ultimate Ingot: nine rows of nine different metals.", "item " + X + "the_ultimate_ingot", "25s " + X + "the_ultimate_nugget*3 200x", "ultimate", frame="challenge"),
], "extendedcrafting"),
chapter("alchemy", "Alchemy", T + "philosophers_stone", "dark_purple", "crying_obsidian", "Everything is worth something. This is Transmuta.", [
 Q("dust", T + "low_covalence_dust", "Pinch of Something", "Craft covalence dust.", "item " + " ".join(T + i + "_covalence_dust" for i in ("low", "medium", "high")), "3s charcoal*16"),
 Q("stone", T + "philosophers_stone", "The Red Stone", "Craft a philosopher's stone.", "item " + T + "philosophers_stone", "6s redstone_block*2", "dust"),
 Q("coal", T + "alchemical_coal", "Worth More Than Coal", "Make alchemical coal with the stone.", "item " + T + "alchemical_coal", "4s coal_block*3", "stone"),
 Q("table", T + "transmutation_table", "Everything Is Something", "Craft a transmutation table. Burn an item to learn it, then make it again from its EMC.", "item " + T + "transmutation_table", "8s obsidian*8", "stone", frame="goal"),
 Q("klein", T + "klein_star_ein", "A Star That Holds More", "Craft a Klein Star to store EMC.", "item " + " ".join(T + "klein_star_" + i for i in ("ein", "zwei", "drei", "vier", "sphere", "omega")), "7s diamond*3", "coal"),
 Q("collector", T + "collector_mk1", "Sunlight, Bottled", "Craft an energy collector. It makes EMC out of light.", "item " + " ".join(T + f"collector_mk{i}" for i in (1, 2, 3)), "8s glowstone*16", "table"),
 Q("condenser", T + "condenser_mk1", "More of the Same", "Craft an energy condenser. Show it one item and it makes copies.", "item " + T + "condenser_mk1 " + T + "condenser_mk2", "10s diamond*6", "collector"),
 Q("dark", T + "dark_matter", "Dark Matter", "Craft dark matter.", "item " + T + "dark_matter", "12s diamond_block", "klein", frame="goal"),
 Q("digger", T + "dm_pick", "Dig Like You Mean It", "Craft a dark matter pickaxe.", "item " + T + "dm_pick " + T + "dm_hammer", "10s golden_apple*4", "dark"),
 Q("wind", T + "swiftwolf_rending_gale", "Let Go of the Ground", "Craft Swiftwolf's Rending Gale. It lets you fly for EMC.", "item " + T + "swiftwolf_rending_gale", "15s feather*32", "dark"),
 Q("red", T + "red_matter", "Red Matter", "Craft red matter.", "item " + T + "red_matter", "20s " + T + "aeternalis_fuel*4 200x", "digger", frame="challenge"),
], "transmuta"),
chapter("miners", "Miners and Cables", M + "miner", "blue", "polished_deepslate", "Let the machines do the digging. This is Infinity Nexus.", [
 Q("component", N + "redstone_component", "Small Beginnings", "Craft a redstone component.", "item " + N + "redstone_component", "3s copper_ingot*12"),
 Q("cable", C + "cable_item_t1", "Move Along", "Craft an item cable.", "item " + " ".join(C + f"cable_item_t{i}" for i in (1, 2, 3, 4)), "4s chest*4", "component"),
 Q("energy", C + "cable_energy_t1", "Current Events", "Craft an energy cable.", "item " + " ".join(C + f"cable_energy_t{i}" for i in (1, 2, 3, 4)), "4s gold_ingot*6", "component"),
 Q("logic", N + "logic_component", "One Step Up", "Craft a logical component.", "item " + N + "logic_component", "5s iron_block", "component"),
 Q("structure", M + "wood_structure", "Wooden Frame", "Craft wooden structure blocks for the miner's tower.", "item " + M + "wood_structure", "5s amethyst_shard*16", "logic"),
 Q("miner", M + "miner", "Something Below", "Craft a miner. It digs up what lies under it, so build it in the Nether or the End: there is nothing under a sky island.", "item " + M + "miner", "10s copper_block*4 ender_pearl*4", "structure", frame="goal"),
 Q("crystal", M + "amber_crystal", "Strange Crystals", "Let the miner find a crystal.", "item " + " ".join(M + i + "_crystal" for i in "amber marine citrium rubium demetrium agate darium termurium".split()), "8s diamond*4", "miner"),
 Q("speed", N + "speed_upgrade", "Faster, Please", "Craft a speed upgrade.", "item " + N + "speed_upgrade", "6s redstone_block*2", "miner"),
 Q("infinity", N + "infinity_component", "Never Wears Out", "Craft an infinity component.", "item " + N + "infinity_component", "20s netherite_ingot 200x", "crystal", frame="challenge"),
], "infinity_nexus_core"),
chapter("beyond", "Nether and End", "ender_eye", "dark_red", "netherrack", "Two doors, and a dragon behind the second.", [
 Q("nether", "obsidian", "Through the Fire", "Go to the Nether. The first Ember chest has what a portal needs.", "dim the_nether", "5s golden_carrot*8"),
 Q("compass", "compass", "Point the Way", "Craft a Papillon Compass. It finds any biome or structure, such as a fortress.", "data compass papillon_compass", "4s amethyst_shard*8", "nether", "papillon_compass"),
 Q("blaze", "blaze_rod", "Fire on a Stick", "Kill a blaze.", "kill blaze", "5s magma_cream*4", "nether"),
 Q("brew", "brewing_stand", "Drink This", "Brew a potion.", "on brewed_potion", "5s nether_wart*8 glass_bottle*6", "blaze"),
 Q("skull", "wither_skeleton_skull", "A Rare Head", "Get a wither skeleton skull.", "item wither_skeleton_skull", "8s wither_skeleton_skull", "blaze"),
 Q("wither", "nether_star", "Three Heads Are Worse", "Kill the Wither. Do it far away from your island.", "kill wither", "20s beacon 200x", "skull", frame="challenge"),
 Q("end", "end_portal_frame", "The Other Door", "Go to the End. The first Hollow chest holds a whole portal.", "dim the_end", "8s arrow*64", "blaze"),
 Q("dragon", "dragon_head", "Free the End", "Kill the Ender Dragon.", "kill ender_dragon", "25s dragon_breath*8 300x", "end", frame="challenge"),
 Q("elytra", "elytra", "No Longer Falling", "Find an elytra in an End city.", "item elytra", "12s firework_rocket*32", "dragon", frame="goal"),
 Q("shell", "shulker_box", "A Box in a Box", "Craft a shulker box.", "item #minecraft:shulker_boxes", "8s shulker_shell*2", "end"),
 Q("beacon", "beacon", "Seen From Everywhere", "Light a beacon.", "on construct_beacon", "15s diamond_block", "wither"),
 Q("plane", "minecart", "Take Off", "Craft the Papillon Biplane and fly it. It needs a runway.", "data minecart papillon_aircraft", "8s firework_rocket*16", "nether", "papillon_aircraft"),
]),
chapter("deep", "The Deep Metals", D + "voidium_ingot", "dark_aqua", "gilded_blackstone", "Harder than netherite, and then harder again.", [
 Q("stellarite", D + "stellarite_ingot", "Fallen Star", "Smelt stellarite. The ore needs a netherite pickaxe.", "item " + D + "stellarite_ingot", "10s netherite_scrap*4"),
 Q("pick", D + "stellarite_pickaxe", "The Next Pickaxe", "Craft a stellarite pickaxe.", "item " + D + "stellarite_pickaxe", "8s blaze_rod*6", "stellarite"),
 Q("infernium", D + "infernium_ingot", "Still Burning", "Smelt infernium. The ore needs a stellarite pickaxe.", "item " + D + "infernium_ingot", "12s netherite_scrap*4", "pick"),
 Q("voidium", D + "voidium_ingot", "Made of Nothing", "Smelt voidium. The ore needs an infernium pickaxe.", "item " + D + "voidium_ingot", "15s netherite_ingot 100x", "infernium", frame="goal"),
 Q("alloy", D + "voidium_stellarite_alloy_ingot", "Two in One", "Make one of the three deep alloys.", "item " + " ".join(D + i + "_alloy_ingot" for i in ("infernium_stellarite", "voidium_infernium", "voidium_stellarite")), "15s diamond_block*2", "voidium"),
 Q("sword", D + "voidium_sword", "The Last Sword", "Craft a voidium sword.", "item " + D + "voidium_sword", "12s experience_bottle*32", "voidium"),
 Q("armor", D + "voidium_chestplate", "Nothing Gets Through", "Craft the full set of voidium armour.", "all " + " ".join(D + "voidium_" + i for i in ("helmet", "chestplate", "leggings", "boots")), "30s enchanted_golden_apple*2 300x", "voidium", frame="challenge"),
], "vastdepths"),
chapter("trials", "The Trials", "trial_key", "gold", "deepslate_tiles", "Three waves and a boss, in a hall of its own.", [
 Q("t1", "iron_sword", "Trial of Roots", "Win the first trial. It opens in the Quarry phase.", "fn", "10s iron_block*2 golden_apple*2"),
 Q("t2", "iron_axe", "Trial of Iron", "Win the second trial. It opens in the Dunes phase.", "fn", "15s diamond*6 golden_apple*3", "t1"),
 Q("t3", "bow", "Trial of Frost", "Win the third trial. It opens in the Geode phase.", "fn", "20s diamond_block totem_of_undying", "t2"),
 Q("t4", "blaze_powder", "Trial of Embers", "Win the fourth trial. It opens in the Starfall phase.", "fn", "25s netherite_ingot*2 enchanted_golden_apple", "t3", frame="goal"),
 Q("t5", "echo_shard", "Trial of Silence", "Win the fifth trial. It opens in the Starforge phase.", "fn", "35s nether_star netherite_ingot*3", "t4", frame="goal"),
 Q("t6", "nether_star", "Trial of the Star", "Win the sixth trial. It opens in the Abyss phase.", "fn", "60s nether_star*3 netherite_block 500x", "t5", frame="goal"),
 Q("t7", "honey_block", "Trial of Honey", "Win the seventh trial. Bees come in swarms, so bring armour and a shield. It opens in the Prism phase.", "fn", "60s nether_star*2 enchanted_golden_apple*2 500x", "t6", frame="goal"),
 Q("t8", "netherite_chestplate", "Trial of Relics", "Win the eighth trial. Its foes wear Apotheosis gear and drop it. It opens in the Wildseed phase.", "fn", "70s nether_star*3 netherite_ingot*6 600x", "t7", frame="goal"),
 Q("t9", "lightning_rod", "Trial of Storms", "Win the ninth trial. Keep moving: the lightning looks for you.", "fn", "80s nether_star*4 heavy_core 700x", "t8", frame="goal"),
 Q("t10", "golden_helmet", "Trial of the Crown", "Win the last trial. Six old bosses come back, and then the one who wears the crown.", "fn", "150s netherite_block*2 nether_star*6 2000x", "t9", frame="challenge"),
]),
chapter("seed", "The Seed", "blockseed:heart", "green", "mossy_stone_bricks", "What the block becomes when you look after it.", [
 Q("upgrade", "bone_meal", "Better Soil", "Buy your first upgrade for the block.", "fn", "5s bone_meal*16"),
 Q("twin", "grass_block", "Twins", "Grow a second block. The Ember phase opens this upgrade.", "fn", "15s golden_carrot*16", "upgrade", frame="goal"),
 Q("count_500", "iron_pickaxe", "Five Hundred Times", "Mine the block 500 times.", "fn", "10s diamond*4 100x", "upgrade"),
 Q("count_1000", "golden_pickaxe", "A Thousand Times", "Mine the block 1,000 times.", "fn", "15s diamond_block 200x", "count_500"),
 Q("wild", "moss_block", "Everything, Forever", "Reach the Wildseed phase.", "fn", "30s netherite_ingot 300x", "count_1000", frame="goal"),
 Q("count_2500", "diamond_pickaxe", "Still the Same Block", "Mine the block 2,500 times.", "fn", "30s nether_star 400x", "wild"),
 Q("count_5000", "netherite_pickaxe", "It Knows Your Name", "Mine the block 5,000 times.", "fn", "60s nether_star*2 800x", "count_2500", frame="challenge"),
 Q("heart", "blockseed:heart", "The Heart of the Seed", "Craft the Heart at the ultimate crafting table. It asks for the best of every mod, and it makes the block richer forever.", "item blockseed:heart", "100s 1000x", "wild", frame="challenge"),
]),
]

# (item, how many, price in seeds)
SHOP = [
 ("living", "Animals and people", "egg", [("cow_spawn_egg", 2, 6), ("sheep_spawn_egg", 2, 6), ("pig_spawn_egg", 2, 6), ("chicken_spawn_egg", 2, 5), ("bee_spawn_egg", 2, 8), ("wolf_spawn_egg", 1, 8), ("cat_spawn_egg", 1, 8), ("horse_spawn_egg", 2, 12), ("axolotl_spawn_egg", 2, 12), ("villager_spawn_egg", 1, 15), ("allay_spawn_egg", 1, 20), ("sniffer_spawn_egg", 2, 30)]),
 ("ground", "Ground and garden", "grass_block", [("grass_block", 16, 3), ("sand", 32, 3), ("clay", 16, 4), ("lava_bucket", 1, 4), ("water_bucket", 1, 3), ("bone_meal", 32, 4), ("cherry_sapling", 4, 5), ("pale_oak_sapling", 4, 6), ("glow_berries", 16, 4), ("mycelium", 8, 8), ("budding_amethyst", 1, 25), ("spawner", 1, 40)]),
 ("useful", "Useful things", "ender_chest", [("name_tag", 1, 5), ("saddle", 1, 6), ("experience_bottle", 16, 8), ("golden_apple", 2, 10), ("ender_pearl", 8, 10), ("firework_rocket", 32, 10), ("shulker_box", 1, 20), ("end_portal_frame", 12, 40), ("totem_of_undying", 1, 30), ("trident", 1, 30), ("nether_star", 1, 60), ("elytra", 1, 90)]),
]

# id, name, what it does, price of each level, phase number that opens it, shown icon
UPGRADES = [
 ("rich", "Rich Soil", "Each level makes ores and other good blocks come up 5% more often.", [10, 20, 35, 55, 80], 0, "coarse_dirt"),
 ("cache", "Deep Pockets", "Each level makes small caches come up more often.", [8, 16, 28, 40, 60], 0, "barrel"),
 ("soft", "Soft Landing", "Each level makes a fall hurt less. The last one makes it free.", [6, 12, 24], 0, "feather"),
 ("bloom", "Long Bloom", "Each level makes an ore bloom last ten blocks longer.", [12, 24, 40], 2, "raw_gold_block"),
 ("twins", "Twin Seed", "Each level grows one more block, four steps away from the first.", [50, 100, 160], 9, "grass_block"),
]

def mob(type, n, hp=None, hand=None, armor=None, name=None, scale=None, dmg=None, speed=None, extra="", rank=None): return dict(rank=rank, type=type, n=n, hp=hp, hand=hand, armor=armor, name=name, scale=scale, dmg=dmg, speed=speed, extra=extra)
# name, colour of the bar, phase number that opens it, three waves, the boss
TRIALS = [
 ("Trial of Roots", "green", 2, [[mob("zombie", 4)], [mob("zombie", 3), mob("spider", 3)], [mob("skeleton", 3), mob("zombie", 3, hand="iron_sword"), mob("spider", 2)]],
  mob("husk", 1, 70, "iron_sword", "chainmail", "Old Root", 1.5, 5)),
 ("Trial of Iron", "white", 5, [[mob("zombie", 5, armor="iron", hand="iron_axe")], [mob("skeleton", 5, armor="chainmail"), mob("creeper", 2)], [mob("vindicator", 3), mob("zombie", 4, armor="iron", hand="iron_sword")]],
  mob("vindicator", 1, 140, "iron_axe", "iron", "Rustjaw", 1.5, 8)),
 ("Trial of Frost", "blue", 8, [[mob("stray", 5)], [mob("stray", 4, armor="iron"), mob("polar_bear", 2, extra="AngerTime:12000")], [mob("stray", 5, armor="diamond"), mob("witch", 2)]],
  mob("stray", 1, 220, "bow", "diamond", "Whiteout", 1.7, 6, 0.32)),
 ("Trial of Embers", "red", 10, [[mob("blaze", 5)], [mob("magma_cube", 4, extra="Size:3"), mob("wither_skeleton", 4, hand="stone_sword")], [mob("piglin_brute", 4, hand="golden_axe", extra="IsImmuneToZombification:1b"), mob("blaze", 4)]],
  mob("piglin_brute", 1, 360, "netherite_axe", "netherite", "The Cinder King", 1.7, 12, extra="IsImmuneToZombification:1b")),
 ("Trial of Silence", "purple", 13, [[mob("enderman", 4), mob("cave_spider", 6)], [mob("vindicator", 5, armor="diamond"), mob("evoker", 2)], [mob("wither_skeleton", 7, hand="diamond_sword", armor="diamond"), mob("witch", 3)]],
  mob("evoker", 1, 450, None, None, "The Listener", 1.6, None)),
 ("Trial of the Star", "yellow", 15, [[mob("piglin_brute", 6, hand="netherite_axe", armor="diamond", extra="IsImmuneToZombification:1b")], [mob("ravager", 3), mob("evoker", 3)], [mob("wither_skeleton", 8, hand="netherite_sword", armor="netherite"), mob("blaze", 6)]],
  mob("ravager", 1, 1000, None, None, "The Gardener", 1.8, 24, 0.34)),
 ("Trial of Honey", "yellow", 16, [[mob("bee", 8, 24, scale=1.4, dmg=8)], [mob("bee", 6, 24, scale=1.4, dmg=8), mob("slime", 4, extra="Size:3")], [mob("bee", 8, 30, scale=1.6, dmg=10), mob("witch", 3), mob("bogged", 4, armor="diamond", hand="bow")]],
  mob("bogged", 1, 1000, "bow", "netherite", "The Beekeeper", 2.0, 14, 0.33, extra="active_effects:[{id:\"minecraft:resistance\",amplifier:0b,duration:-1,show_particles:0b}]", rank="epic")),
 ("Trial of Relics", "purple", 17, [[mob("zombie", 5, 80, "diamond_sword", "diamond", rank="uncommon")], [mob("skeleton", 5, 90, "bow", "diamond", rank="rare")], [mob("vindicator", 4, 140, "netherite_axe", "netherite", dmg=12, rank="rare"), mob("evoker", 2)]],
  mob("vindicator", 1, 1000, "netherite_axe", "netherite", "The Collector", 1.9, 22, 0.36, extra="active_effects:[{id:\"minecraft:resistance\",amplifier:1b,duration:-1,show_particles:0b}]", rank="epic")),
 ("Trial of Storms", "blue", 17, [[mob("breeze", 5)], [mob("breeze", 3), mob("creeper", 4, extra="powered:1b")], [mob("breeze", 5, 60), mob("stray", 5, armor="netherite")]],
  mob("breeze", 1, 1000, None, None, "The Tempest", 2.4, None, extra="active_effects:[{id:\"minecraft:resistance\",amplifier:1b,duration:-1,show_particles:0b}]", rank="epic")),
 ("Trial of the Crown", "red", 17, [[mob("husk", 1, 350, "iron_sword", "netherite", "Old Root", 1.6, 14), mob("vindicator", 1, 400, "iron_axe", "netherite", "Rustjaw", 1.6, 18)], [mob("stray", 1, 500, "bow", "netherite", "Whiteout", 1.7, 10, 0.33), mob("piglin_brute", 1, 600, "netherite_axe", "netherite", "The Cinder King", 1.7, 20, extra="IsImmuneToZombification:1b")], [mob("evoker", 1, 500, None, None, "The Listener", 1.6), mob("ravager", 1, 900, None, None, "The Gardener", 1.8, 26, 0.34)]],
  mob("wither_skeleton", 1, 1000, "netherite_sword", "netherite", "The Hollow Crown", 2.6, 28, 0.36, extra="active_effects:[{id:\"minecraft:resistance\",amplifier:2b,duration:-1,show_particles:0b}]", rank="mythic")),
]

# (item, how many, seeds, from which phase on)
ORDERS = [("cobblestone", 64, 2, 0), ("oak_log", 32, 2, 0), ("bread", 16, 3, 0), ("dirt", 64, 2, 0), ("wheat", 32, 3, 0), ("torch", 48, 2, 0)]
