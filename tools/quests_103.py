"""The eight chapters that came with 1.0.3."""
from bees import BEES
from quests import Q, chapter
B = "metabees:"; MM = "metamachines:"; MS = "metaseeds:"; MO = "metamobs:"; MA = "metaapotheosis:"; AP = "apotheosis:"; Z = "metaae2:"; G = "metagear:"; P = "metapower:"; V = "vastores:"; SG = "silentgems:"
any_ = lambda ns, end, ids: "item " + " ".join(ns + i + end for i in ids.split())
def bee(id, title, text, reward, parent, frame="task"):
    home = BEES[id]["lives"]     # a bench waits for the phase of the young one
    return Q(id, B + id + "_bee", title, text + (f" Phase: {home}." if home != "Bred only" else " Phase: Prism."), f"item {B}{id}_bee", reward, parent, frame=frame)
bees = chapter("bees", "Beekeeping", B + "apiary", "yellow", "honeycomb_block", "Every bee knows one thing. Show it a piece, and it brings you more.", [
 Q("nest", B + "meadow_nest", "It Hums", "Craft a Bee Jar. Wild Nests grow from the block in many phases, and the first sky island is full of them.", "item " + B + "bee_jar", "3s glass*12 flower_pot*2"),
 bee("meadow", "Lid On", "Catch a Meadow Bee. Right-click a bee or its nest with an empty jar.", "3s " + B + "bee_jar*2", "nest"),
 Q("album", B + "bee_album", "Twenty-Four Pages", "Craft a Bee Album. It shows where every bee lives and which two make a new one.", "item " + B + "bee_album", "3s book*3", "nest"),
 Q("apiary", B + "apiary", "Three Rooms, One Kitchen", "Craft an Apiary and put your bees in. What lies in its Nectar Slot is what they fly to. They never use it up.", "item " + B + "apiary", "5s honeycomb*8", "meadow"),
 Q("comb", B + "meadow_comb", "The First Comb", "Let your bees fill a comb. Flowers near the hive make them faster.", "item " + B + "meadow_comb", "4s bone_meal*24", "apiary"),
 Q("press", B + "comb_press", "Squeeze", "Craft a Comb Press. Four combs become the thing itself, with honey on top.", "item " + B + "comb_press", "5s iron_ingot*8", "comb"),
 Q("drop", B + "honey_drop", "Liquid Gold", "Press some Honey Drops.", "item " + B + "honey_drop", "3s glass_bottle*16", "press"),
 bee("timber", "Knows Every Tree", "Catch a Timber Bee in the Grove. It takes any log as nectar and brings more of the same.", "4s oak_log*32", "apiary"),
 bee("stone", "Hard-Headed", "Catch a Stone Bee in the Quarry.", "4s stone_bricks*32", "timber"),
 bee("clay", "Feet of Clay", "Catch a Clay Bee.", "4s bricks*16", "timber"),
 bee("coal", "Sooty", "Catch a Coal Bee.", "4s coal*24", "stone"),
 bee("copper", "Turns Green Later", "Catch a Copper Bee.", "4s copper_ingot*24", "stone"),
 bee("iron", "Wings of Steel", "Catch an Iron Bee. Two raw iron for four combs, day after day.", "5s iron_block*2", "stone"),
 bee("sand", "Gets Everywhere", "Catch a Sand Bee in the Tides.", "4s glass*32", "clay"),
 bee("frost", "Cold Feet", "Catch a Frost Bee in Frostline.", "5s blue_ice*8", "coal"),
 bee("slime", "Bouncy Landing", "Catch a Slime Bee in Lushlight.", "5s slime_block*2", "clay"),
 Q("honey", B + "swift_honey", "Honey With Something Extra", "Make one of the six special honeys. Ember Honey keeps fire away, and Ender Honey makes falls soft.", any_(B, "_honey", "swift stone tide ember ender royal"), "8s " + B + "honey_drop*12", "drop", frame="goal"),
 Q("tide", B + "tide_honey", "Breathe Out", "Make Tide Honey from a Lapis Comb. You breathe under water for a while.", "item " + B + "tide_honey", "7s sponge", "honey", opt=True),
 Q("emberh", B + "ember_honey", "Fireproof Sweets", "Make Ember Honey from an Ember Comb.", "item " + B + "ember_honey", "9s magma_cream*8", "honey", opt=True),
 Q("enderh", B + "ender_honey", "A Soft Way Down", "Make Ender Honey from an Ender Comb.", "item " + B + "ender_honey", "9s feather*32", "honey", opt=True),
 Q("basic", B + "bee_album", "All Ten", "Have had each of the ten basic bees.", "all " + " ".join(B + i + "_bee" for i in "meadow timber stone clay coal copper iron sand slime frost".split()), "25s " + B + "bee_jar*4 diamond*6 200x", "iron copper coal frost slime sand", frame="challenge"),
], "metabees", group=2, flow="both")

metab = chapter("metab", "Metabees", B + "diamond_bee", "gold", "yellow_glazed_terracotta", "Glowing wings, no sleep. Two bees on a Honey Bench can make a third.", [
 Q("bench", B + "honey_bench", "A Quiet Corner", "Craft a Honey Bench. Put two bees and honey on it. The bench shows the pairs you know. A young bee needs its phase.", "item " + B + "honey_bench", "6s " + B + "honey_drop*8"),
 bee("gold", "Worth Its Weight in Wings", "Breed a Gold Bee from Copper and Iron.", "8s gold_block", "bench"),
 bee("redstone", "Live Wire", "Breed a Redstone Bee from Coal and Iron.", "8s redstone_block*3", "bench"),
 bee("lapis", "Deep Blue", "Breed a Lapis Bee from Clay and Frost.", "8s lapis_block*3", "bench"),
 bee("quartz", "Clear Thinking", "Breed a Quartz Bee from Sand and Gold.", "9s quartz_block*8", "gold"),
 bee("emerald", "Knows a Good Deal", "Breed an Emerald Bee from Slime and Gold.", "10s emerald*8", "gold"),
 bee("alloy", "Mixed Metals", "Breed an Alloy Bee from Copper and Gold. It takes any metal from Vast Ores as nectar.", "10s iron_block*4", "gold"),
 bee("ember", "Hot Wings", "Breed an Ember Bee from Gold and Redstone. It brings blaze rods.", "10s blaze_rod*8", "redstone gold"),
 bee("certus", "Tuned to the Network", "Breed a Certus Bee from Quartz and Redstone.", "10s quartz*48", "quartz redstone"),
 bee("amethyst", "Rings Like a Bell", "Breed an Amethyst Bee from Lapis and Quartz.", "10s amethyst_block*12", "lapis quartz"),
 bee("ender", "Here, There", "Breed an Ender Bee from Amethyst and Emerald.", "12s ender_pearl*12", "amethyst emerald"),
 bee("diamond", "One Is Enough", "Breed a Diamond Bee from Coal and Amethyst. A single diamond in the Nectar Slot keeps it busy forever.", "20s diamond*8 100x", "amethyst", "goal"),
 Q("dcomb", B + "diamond_comb", "It Glitters", "Take your first Diamond Comb. Four of them make a diamond.", "item " + B + "diamond_comb", "10s diamond*4", "diamond"),
 bee("gem", "All the Colours", "Breed a Gem Bee from Diamond and Emerald. It works with any gem from Silent's Gems.", "15s emerald_block*2", "diamond emerald"),
 bee("netherite", "Slow and Sure", "Breed a Netherite Bee from Diamond and Ember. It takes its time.", "30s netherite_scrap*4 200x", "diamond ember", "goal"),
 bee("prism", "The Bee of Everything", "Breed the Prism Bee from Gem and Netherite. It works with any nectar another bee knows.", "80s nether_star*2 1000x", "gem netherite", "challenge"),
 Q("meta", B + "meta_apiary", "Six Rooms, Three Kitchens", "Craft a Meta Apiary. It holds six bees and three nectars, takes speed cards and fills a vault nearby.", "item " + B + "meta_apiary", "15s honey_block*8", "bench", frame="goal"),
 Q("fast", Z + "speed_card", "Busy, Busier", "Have eight Meta Speed Cards for your hives.", "many 8 " + Z + "speed_card", "12s redstone_block*8", "meta"),
 Q("royal", B + "royal_honey", "Fit for a Queen", "Make Royal Honey from a Gold Comb.", "item " + B + "royal_honey", "10s golden_apple*4", "gold"),
 Q("friend", G + "module_bee", "They Like You", "Craft a Bee Friend Module and put it into a piece of Meta Gear. Wild metabees come to you by themselves.", "item " + G + "module_bee", "12s honey_bottle*16", "meta", "metagear"),
 Q("shelf", B + "netherite_comb", "The Comb Collection", "Have had a comb from each metabee but the Prism Bee.", "all " + " ".join(B + i + "_comb" for i in "gold redstone lapis quartz diamond emerald amethyst ember ender certus alloy gem netherite".split()), "120s nether_star*3 netherite_block 1500x", "netherite ender certus alloy", frame="challenge"),
], "metabees", group=2)

seedy = lambda id, title, text, reward, parent, mod=None, frame="task": Q(id, MS + id + "_seeds", title, text, f"item {MS}{id}_seeds", reward, parent, mod, frame=frame)
mseeds = chapter("mseeds", "Meta Seeds", MS + "diamond_seeds", "green", "moss_block", "Plants that grow metal. Bees need no room, but a field gives far more.", [
 Q("e1", MS + "essence_1", "A Pinch of Something", "Craft Meta Essence I from wheat seeds, bone meal and a Meta Crystal.", "item " + MS + "essence_1", "6s " + MS + "essence_1*4"),
 seedy("iron", "Rusty Roots", "Craft Iron Seeds and plant them on farmland. Four petals make one ingot.", "8s iron_block", "e1"),
 seedy("coal", "Black Thumb", "Craft Coal Seeds.", "6s coal_block*3", "e1"), seedy("clay", "Pot Plant", "Craft Clay Seeds.", "6s bricks*32", "e1"), seedy("copper", "Penny Flowers", "Craft Copper Seeds.", "6s copper_block*4", "e1"),
 seedy("slime", "Sticky Fingers", "Craft Slime Seeds.", "7s slime_block*3", "coal"), seedy("tin", "Tin Ear", "Craft Tin Seeds.", "6s iron_ingot*16", "copper", "vastores"),
 Q("petal", MS + "iron_petal", "He Loves Me", "Pick your first Iron Petals.", "item " + MS + "iron_petal", "6s bone_meal*32", "iron"),
 Q("e2", MS + "essence_2", "Stronger Stuff", "Craft Meta Essence II. Ripe crops drop essence now and then, too.", "item " + MS + "essence_2", "8s gold_ingot*8", "petal"),
 seedy("redstone", "Power Plant", "Craft Redstone Seeds.", "8s redstone_block*3", "e2"), seedy("gold", "Goldenrod", "Craft Gold Seeds.", "8s gold_block*2", "e2"), seedy("quartz", "Crystal Clear", "Craft Quartz Seeds.", "8s quartz_block*8", "e2"), seedy("glowstone", "Night Bloom", "Craft Glowstone Seeds.", "8s glowstone*12", "e2"),
 seedy("lapis", "Bluebells", "Craft Lapis Seeds.", "8s lapis_block*3", "e2"), seedy("amethyst", "Lavender, Sort Of", "Craft Amethyst Seeds.", "9s amethyst_block*12", "quartz"), seedy("silver", "Silver Lining", "Craft Silver Seeds.", "8s gold_ingot*12", "gold", "vastores"), seedy("blaze", "Firecracker", "Craft Blaze Seeds.", "10s blaze_rod*8", "glowstone"),
 Q("e3", MS + "essence_3", "Shining Soil", "Craft Meta Essence III.", "item " + MS + "essence_3", "12s diamond*4", "gold redstone"),
 seedy("diamond", "Best Friends", "Craft Diamond Seeds.", "20s diamond_block", "e3", frame="goal"), seedy("emerald", "Greener Grass", "Craft Emerald Seeds.", "15s emerald_block*2", "e3"), seedy("ender", "Look Away From the Flowers", "Craft Ender Seeds.", "15s ender_pearl*16", "e3"), seedy("certus", "Grown for the Network", "Craft Certus Seeds.", "12s quartz_block*16", "e3", "ae2_horizon"),
 Q("e4", MS + "essence_4", "The Last Essence", "Craft Meta Essence IV.", "item " + MS + "essence_4", "25s netherite_scrap*3", "diamond emerald"),
 seedy("netherite", "Under the Roots", "Craft Netherite Seeds.", "35s netherite_ingot*2 200x", "e4", frame="goal"), seedy("iridium", "Hardest Flower There Is", "Craft Iridium Seeds.", "30s diamond_block*3", "e4", "vastores"),
 Q("creative", MS + "creative_seed", "Creative Seed", "Craft the Creative Seed. It grows into any plant you choose, over and over, and it never needs replanting.", "item " + MS + "creative_seed", "120s nether_star*3 1000x", "netherite", frame="challenge"),
], "ae2_horizon metaae2 metaseeds", group=2)

mbig = chapter("mbig", "Big Machines", MM + "bloom_engine", "aqua", "cyan_glazed_terracotta", "Three blocks wide, three deep, three high. Click the core, and it shows you where everything goes.", [
 Q("frame", MM + "meta_frame", "Bones of a Machine", "Craft Meta Frames. All four big machines stand on them.", "item " + MM + "meta_frame", "6s " + MM + "meta_frame*4"),
 Q("glass", MM + "meta_glass", "Look Inside", "Craft Meta Glass.", "item " + MM + "meta_glass", "5s glass*32", "frame"),
 Q("lens", MM + "meta_lens", "Focus", "Craft a Meta Lens. It sits on top in the middle.", "item " + MM + "meta_lens", "6s diamond*2", "glass"),
 Q("sixteen", MM + "meta_frame", "Twenty Will Do", "Have 20 Meta Frames at once. Sneak-click a core, and the machine builds itself from what you carry.", "many 20 " + MM + "meta_frame", "8s iron_block*4", "frame"),
 Q("bloom", MM + "bloom_engine", "Bloom Engine", "Craft a Bloom Engine. Crops in the 9 by 9 around it grow 50% faster, and every speed card adds as much again.", "item " + MM + "bloom_engine", "12s bone_block*16", "lens sixteen", frame="goal"),
 Q("range", MM + "range_card", "A Wider Garden", "Craft a Range Card. The 9 by 9 becomes 17 by 17.", "item " + MM + "range_card", "10s ender_pearl*8", "bloom"),
 Q("harvest", MM + "harvest_card", "Hands Free", "Craft a Harvest Card. The engine picks what is ripe, plants it again and stores it in your vault.", "item " + MM + "harvest_card", "10s golden_carrot*24", "bloom"),
 Q("forge", MM + "ember_forge", "Ember Forge", "Get an Ember Forge. One waits in a chest on Cinderhold. It smelts nine stacks at once and makes two ingots from an ore.", "item " + MM + "ember_forge", "16s blast_furnace*2 blaze_rod*8", "lens sixteen", frame="goal"),
 Q("cores", Z + "core_3", "Heart of the Matter", "Craft a Meta Core III. The bigger machines are built around it.", "item " + Z + "core_3", "12s diamond_block", "bloom"),
 Q("nine", "iron_block", "Nine Stacks at Once", "Have 64 blocks of iron. The forge makes short work of it.", "many 64 iron_block", "15s " + Z + "speed_card*2", "forge"),
 Q("three", Z + "speed_card", "Three for One", "Have four speed cards for the forge. With all four, an ore gives three ingots.", "many 4 " + Z + "speed_card", "10s raw_gold_block*2", "forge"),
 Q("quarry", MM + "sky_quarry", "Sky Quarry", "Craft a Sky Quarry. It turns power into the ores of any phase you have finished.", "item " + MM + "sky_quarry", "25s diamond_block*2", "forge", frame="goal"),
 Q("feed", P + "generator_2", "It Eats Power", "Craft a Meta Generator II or better and put it beside the quarry.", "item " + " ".join(P + f"generator_{i}" for i in (2, 3, 4)), "12s redstone_block*12", "quarry", "metapower"),
 Q("reactor", MM + "star_reactor", "Star Reactor", "Craft a Star Reactor. It burns nether stars and honeycomb for more power than any generator.", "item " + MM + "star_reactor", "40s nether_star*2 300x", "quarry", frame="goal"),
 Q("fuel", "honeycomb", "Runs on Honey", "Collect 64 honeycombs for the reactor.", "many 64 honeycomb", "10s honeycomb_block*16", "reactor"),
 Q("all", MM + "star_reactor", "The Whole Hall", "Have had all four big machines and both new cards.", "all " + " ".join(MM + i for i in ("bloom_engine", "ember_forge", "sky_quarry", "star_reactor", "range_card", "harvest_card")), "80s netherite_ingot*4 " + Z + "speed_card*8 800x", "reactor range harvest", frame="challenge"),
], "ae2_horizon metaae2 metamachines", group=2)

relics = chapter("relics", "Relics and Gems", MA + "relic_vault", "light_purple", "purpur_block", "Found gear with powers of its own. This is Apotheosis, with a few Meta machines for it.", [
 Q("scrap", AP + "mysterious_scrap_metal", "Something Old", "Take a piece of found gear apart on a Salvaging Table, and get Mysterious Scrap Metal.", "item " + AP + "mysterious_scrap_metal", "5s iron_ingot*12"),
 Q("salvage", AP + "salvaging_table", "Nothing Wasted, Again", "Craft a Salvaging Table.", "item " + AP + "salvaging_table", "5s " + AP + "mysterious_scrap_metal*6", "scrap"),
 Q("dust", AP + "gem_dust", "Dust to Dust", "Crush a gem you don't need into Gem Dust.", "item " + AP + "gem_dust", "5s " + AP + "gem_dust*4", "scrap"),
 Q("gem", AP + "gem_combatant", "It Has a Place", "Find any of the seven gems. Foes with a coloured name drop them.", any_(AP + "gem_", "", "combatant guardian earth brawler tyrannical vampiric marksman"), "6s amethyst_shard*16", "dust"),
 Q("cut", AP + "gem_cutting_table", "Two Make One Better", "Craft a Gem Cutting Table. Two equal gems become one of the next rarity.", "item " + AP + "gem_cutting_table", "7s " + AP + "gem_dust*8", "gem"),
 Q("bow", "bow", "Marked Down", "Craft a bow and look for one with a coloured name. Affixes make even plain gear useful.", "item bow crossbow", "5s spectral_arrow*16", "gem", opt=True),
 Q("shield", "shield", "A Good Wall", "Carry a shield. Bosses with a coloured name hit much harder than their size says.", "item shield", "5s iron_block", "scrap", opt=True),
 Q("fabric", AP + "timeworn_fabric", "Time for Frontier", "Get Timeworn Fabric. When uncommon gear is no longer a surprise, open /apotheosis menu and try the next world tier.", "item " + AP + "timeworn_fabric", "8s " + AP + "timeworn_fabric*4", "salvage", frame="goal"),
 Q("forge", AP + "simple_reforging_table", "Try Again", "Craft a Simple Reforging Table. It gives a piece of gear new powers.", "item " + AP + "simple_reforging_table", "8s lapis_lazuli*24", "fabric"),
 Q("shard", AP + "luminous_crystal_shard", "Time for Ascent", "Get a Luminous Crystal Shard from rare gear. Bring diamond armour before you raise the world tier.", "item " + AP + "luminous_crystal_shard", "12s " + AP + "luminous_crystal_shard*3", "forge", frame="goal"),
 Q("sands", AP + "arcane_sands", "Time for Summit", "Get Arcane Sands from epic gear. Meta or netherite armour should come first.", "item " + AP + "arcane_sands", "20s " + AP + "arcane_sands*3", "shard", frame="goal"),
 Q("pearl", AP + "godforged_pearl", "Time for Pinnacle", "Get a Godforged Pearl from mythic gear. Nothing up here is harder than what comes now.", "item " + AP + "godforged_pearl", "40s " + AP + "godforged_pearl 400x", "sands", frame="challenge"),
 Q("vault", MA + "relic_vault", "A Shelf for Heroes", "Craft a Relic Vault. It keeps 270 pieces of gear and gems and sorts them by rarity, power or sockets.", "item " + MA + "relic_vault", "10s " + Z + "meta_crystal*4", "scrap", "ae2_horizon metaae2 metaapotheosis", frame="goal"),
 Q("salvager", MA + "meta_salvager", "Sort It Out", "Craft a Meta Salvager. Choose a rarity, and it takes everything below apart by itself.", "item " + MA + "meta_salvager", "14s grindstone " + AP + "mysterious_scrap_metal*16", "vault", "ae2_horizon metaae2 metaapotheosis"),
 Q("reforger", MA + "meta_reforger", "Until It Fits", "Craft a Meta Reforger. Say which rarity and which power you want, and it goes on until it has them.", "item " + MA + "meta_reforger", "20s " + AP + "luminous_crystal_shard*4", "salvager", "ae2_horizon metaae2 metaapotheosis", frame="goal"),
 Q("loom", MA + "gem_loom", "Woven Light", "Craft a Gem Loom. It joins equal gems all the way up to Mythic.", "item " + MA + "gem_loom", "20s " + AP + "gem_dust*24", "vault", "ae2_horizon metaae2 metaapotheosis", frame="goal"),
 Q("altar", MA + "boss_altar", "Knock Knock", "Craft a Boss Altar. Pay with Gem Dust, choose a rarity, and be ready.", "item " + MA + "boss_altar", "25s " + AP + "gem_dust*16 golden_apple*4", "reforger loom", "ae2_horizon metaae2 metaapotheosis", frame="goal"),
 Q("seven", AP + "gem_marksman", "Seven Kinds", "Have had each of the seven gems.", "all " + " ".join(AP + "gem_" + i for i in "combatant guardian earth brawler tyrannical vampiric marksman".split()), "35s " + AP + "gem_dust*32 300x", "cut", frame="goal"),
 Q("creative", MA + "creative_gem", "Creative Gem", "Craft the Creative Gem. All seven Mythic gems share one socket, and it is never used up.", "item " + MA + "creative_gem", "120s nether_star*3 1000x", "altar seven", "ae2_horizon metaae2 metaapotheosis", frame="challenge"),
], "apotheosis", group=2)

mkeep = chapter("mkeep", "Mob Keeping", MO + "mob_cage", "red", "red_nether_bricks", "Creatures in a cage give what they always gave, without the noise.", [
 Q("net", MO + "mob_net", "Careful Now", "Craft a Mob Net.", "item " + MO + "mob_net", "4s string*16"),
 Q("full", MO + "full_net", "Got It", "Catch a creature. A strong one has to be weakened first. Bosses and villagers don't fit in.", "item " + MO + "full_net", "6s " + MO + "mob_net", "net"),
 Q("cage", MO + "mob_cage", "Round and Round", "Craft a Mob Cage and put a full net in. The creature inside is only a picture, so it costs no speed.", "item " + MO + "mob_cage", "14s iron_block*3", "full", frame="goal"),
 Q("bones", "bone_block", "A Matter of Bones", "Collect 64 bones.", "many 64 bone", "8s bone_block*16", "cage"),
 Q("powder", "gunpowder", "Handle Gently", "Collect 32 gunpowder.", "many 32 gunpowder", "8s tnt*8", "cage"),
 Q("pearls", "ender_pearl", "Sixteen Eyes", "Collect 16 ender pearls.", "many 16 ender_pearl", "10s ender_eye*4", "bones"),
 Q("rods", "blaze_rod", "A Warm Cage", "Collect 32 blaze rods.", "many 32 blaze_rod", "12s magma_cream*12", "powder"),
 Q("cards", Z + "speed_card", "Spin Faster", "Have four speed cards for a cage.", "many 4 " + Z + "speed_card", "10s redstone_block*6", "cage"),
 Q("skull", "wither_skeleton_skull", "Bad to the Bone", "Get a wither skeleton skull.", "item wither_skeleton_skull", "15s wither_skeleton_skull", "rods"),
 Q("wool", "white_wool", "A Quiet Flock", "Collect 64 white wool. A sheep in a cage never wanders off.", "many 64 white_wool", "7s white_bed*4", "full", opt=True),
 Q("slime", "slime_ball", "It Jiggles", "Collect 32 slime balls.", "many 32 slime_ball", "8s slime_block*4", "powder"),
 Q("shell", "shulker_shell", "Travel Light", "Collect 8 shulker shells.", "many 8 shulker_shell", "15s shulker_box*2", "tears"),
 Q("star", "nether_star", "Built to Lose", "Get a nether star.", "item nether_star", "20s soul_sand*8", "skull", frame="goal"),
 Q("tears", "ghast_tear", "Don't Cry", "Get a ghast tear.", "item ghast_tear", "10s ghast_tear*2", "pearls"),
 Q("four", MO + "mob_cage", "A Small Zoo", "Have four Mob Cages at once.", "many 4 " + MO + "mob_cage", "25s diamond_block", "cards", frame="goal"),
 Q("creative", MO + "creative_cage", "Creative Cage", "Craft the Creative Cage. Four creatures share it, ten times as fast, with twice the experience.", "item " + MO + "creative_cage", "120s nether_star*3 1000x", "four star", frame="challenge"),
], "ae2_horizon metaae2 metamobs", group=2)

isle = lambda id, icon, title, text, reward, parent: Q(id, icon, title, text, "fn", reward, parent, frame="goal")
boss = lambda id, icon, title, text, reward, frame="task": Q(id + "_boss", icon, title, text, "fn", reward, id, frame=frame)
islands = chapter("islands", "Sky Islands", "elytra", "blue", "light_blue_glazed_terracotta", "You are not as alone up here as you thought. Open Islands in this book.", [
 isle("honeyfall", "honeycomb_block", "Honeyfall", "Fly to the first island. It opens in the Quarry phase. Open Islands in this book and press Find it.", "8s golden_apple*2 bread*16", ""),
 boss("honeyfall", "bee_nest", "The Hive Queen", "Step into the giant hive and defeat its queen. A shield helps.", "10s honey_block*8 iron_block*2"),
 isle("rustworks", "waxed_weathered_cut_copper", "Rustworks", "Fly to the island of old machines. It opens in the Tides phase.", "10s redstone_block*4 cooked_beef*16", "honeyfall"),
 boss("rustworks", "crossbow", "The Foreman", "Walk into the hall and defeat the Foreman.", "14s iron_block*4 piston*8"),
 isle("coral", "brain_coral_block", "Coral Crown", "Fly to the floating lagoon. It opens in the Dunes phase.", "12s sea_lantern*12 cooked_salmon*16", "rustworks"),
 boss("coral", "trident", "Captain Brine", "Meet the captain on the crown in the middle of the lagoon.", "18s diamond*6 heart_of_the_sea"),
 isle("frostspire", "blue_ice", "Frostspire", "Fly to the ice tower. It opens in the Lushlight phase.", "14s blue_ice*16 golden_carrot*16", "coral"),
 Q("mark", "wind_charge", "Mind the Step", "Collect a Wind Charge. They save you when the wind throws you off the tower.", "item wind_charge", "6s wind_charge*16", "frostspire", opt=True),
 boss("frostspire", "breeze_rod", "The Cold Wind", "Climb to the top of the spire and defeat what blows there.", "24s diamond*10 emerald_block*2"),
 isle("cinderhold", "magma_block", "Cinderhold", "Fly to the burning fortress. It opens in the Starfall phase. The chest behind its forge holds an Ember Forge.", "18s golden_apple*4 obsidian*24", "frostspire"),
 boss("cinderhold", "blaze_rod", "Furnace Heart", "Defeat the fire that keeps the forge hot. Bring something against flames.", "34s netherite_ingot 300x", "goal"),
 isle("starfall", "crying_obsidian", "Starfall Reach", "Fly to the last island. It opens in the Abyss phase.", "30s ender_pearl*16 experience_bottle*32", "cinderhold"),
 boss("starfall", "nether_star", "The Fallen Star", "Defeat the last guardian under the broken star.", "80s nether_star*2 netherite_ingot*4 1000x", "challenge"),
 Q("wings", "elytra", "Under Your Own Power", "Have an elytra, a Meta Chestplate or the Crown. All six islands lie in a ring, about 600 blocks from home.", "item elytra " + G + "meta_chestplate " + G + "crown_of_creation", "15s firework_rocket*64", "coral", opt=True),
], None, group=3)

FIVE = [Z + "creative_items", P + "creative_power", MA + "creative_gem", MS + "creative_seed", MO + "creative_cage"]
legend = chapter("legend", "Living Legend", G + "crown_of_creation", "gold", "gold_block", "The last page. Five creative goals, ten trials, one crown.", [
 Q("bow", G + "meta_bow", "No Arrows Needed", "Craft a Meta Bow. It is drawn twice as fast, shoots through two foes and never runs out.", "item " + G + "meta_bow", "15s spectral_arrow*32"),
 Q("hammer", G + "meta_hammer", "Five by Five", "Craft a Meta Hammer. Twenty-five blocks with one blow.", "item " + G + "meta_hammer", "25s tnt*16", "bow"),
 Q("module", G + "module_speed", "Room for Three", "Craft a module. Hold it in one hand and a piece of Meta Gear in the other, and use it.", any_(G + "module_", "", "speed reach magnet sight smelt bee"), "12s " + Z + "meta_crystal*4", "bow"),
 Q("modules", G + "module_smelt", "Every Module", "Have had all six modules.", "all " + " ".join(G + "module_" + i for i in "speed reach magnet sight smelt bee".split()), "35s " + Z + "speed_card*4 300x", "module", frame="goal"),
 Q("two", MS + "creative_seed", "Two Down", "Finish any one of the new creative goals: Seed, Cage or Gem.", "item " + " ".join(FIVE[2:]), "60s nether_star*2 500x", "hammer modules", frame="goal"),
 Q("five", FIVE[0], "All Five", "Have had all five: Creative Items, Creative Power, Creative Gem, Creative Seed and Creative Cage.", "all " + " ".join(FIVE), "150s nether_star*5 2000x", "two", frame="challenge"),
 Q("crown", G + "crown_of_creation", "Crown of Creation", "Craft the Crown from all five. Empty Creative Items first. The reward gives you all five back. The Crown lets you fly, and the block will glow for everyone.", "item " + G + "crown_of_creation", "300s " + " ".join(FIVE) + " 5000x", "five", frame="challenge"),
 Q("wild", "dragon_egg", "What Now?", "Have the Crown and the Heart of the Seed. There is nothing left to win, so build something beautiful.", "all " + G + "crown_of_creation blockseed:heart", "500s firework_rocket*64", "crown", frame="challenge"),
], "ae2_horizon metaae2 metagear metapower metaseeds metamobs metaapotheosis", group=3)
NEW = [bees, metab, mseeds, mbig, relics, mkeep, islands, legend]
