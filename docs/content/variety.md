# Content variety

## Items

Before this, a base carried a `shape` number nothing read: every sword looked like every other and the HUD showed
three letters. Now each base, tier and unique has its own pencil silhouette, its own icon, and shows on the figure
that wears it. [items-sheet.png](items-sheet.png) is every one of them.

### One part list, two drawings

`packages/renderer-three/src/pencil/gear` describes an item as a short list of parts (capsules, flat blades, balls,
rings, plates, boxes, arcs, domes, frustums) in the item's own space.

- **Mesh:** `gear-shader.ts` raymarches the list with the vendored pencil lighting, hatching and ink outline. Worn
  pieces are part of the humanoid's own raymarch; `gear_item` draws one item alone (drops on the ground).
- **Icon:** `apps/web/src/features/world/icons.ts` draws the same list as SVG, front on.

So an icon cannot drift from its mesh, and a new family is one function in `forms.ts`. No model or bitmap is
imported, and every shape is original.

### How a look is chosen

| Source                          | Gives                                                                       |
| ------------------------------- | --------------------------------------------------------------------------- |
| `item_bases.json` `form`        | the silhouette family (60 of them, one `forms.ts` builder each)             |
| `item_bases.json` `tint`        | the base's own pencil (cloth, leather, glaze)                               |
| item level (`item_rules.tiers`) | tier 1–5, Rough to Inkbound: every tier adds to or changes the outline      |
| `uniques.json` `mark`, `tint`   | the ornament a unique or set piece adds (19 marks) and its pencil           |
| rarity                          | **accent pencil, line weight, hatching** (below). It never changes the form |

| Rarity    | Accent     | Outline | Hatching |
| --------- | ---------- | ------- | -------- |
| common    | tan        | 1×      | none     |
| magic     | slate blue | 1.2×    | none     |
| rare      | mustard    | 1.45×   | one way  |
| legendary | apricot    | 1.7×    | crossed  |
| unique    | rose brick | 1.9×    | crossed  |
| set piece | leaf green | 1.9×    | one way  |

Icons spread the outline weights further apart than the mesh, so that they read at 38 px.

### New bases

35 bases, each made by one country, with a level band `[from, 99]`. A regional base drops only in its country's
zones (weight 1.5 against a base found anywhere). The top of the band is open because world tiers III and IV raise
every zone to level 75 and 99. The 22 reference bases still drop everywhere.

| Country (from level) | Bases                                                      |
| -------------------- | ---------------------------------------------------------- |
| Hearthmere (1)       | Studio Smock                                               |
| Larkmeadow (10)      | Kindling Hatchet, Lark Quill, Kite Board                   |
| Petalwood (13)       | Pressed-Leaf Blade, Palette Shield                         |
| Reedmarsh (17)       | Eel-Lantern Staff, Fisher's Cap, Weir Greaves              |
| Saltreach (21)       | Quill Sabre, Brine Inkpot, Tide Sandals                    |
| Deepfir (25)         | Fir Bough, Needle Mail                                     |
| Hoarwood (30)        | Loaded Brush, Hogshorn Recurve                             |
| Amberwood (35)       | Amber Crescent, Resin Signet                               |
| Cinderfell (40)      | Nib Sword, Engraver's Burin, Kiln Gauntlets                |
| Umberlea (45)        | Register Stamp, Umber Casque                               |
| Sanguine March (51)  | Scraper Axe, Gate Shutter                                  |
| Bistrewood (57)      | Straightedge                                               |
| Skyfell (63)         | Chalk Stick, Map Tube                                      |
| Strawmere (70)       | Straw Longbow, Straw Brim Hat                              |
| Roseheath (77)       | Briar Circlet                                              |
| Capwood (84)         | Gillskirt, Spore Charm                                     |
| Silverbirch (91)     | Birchbark Plate, Birch Locket                              |

Every one of the 49 zones has at least one regional base in its band, and every class finds a weapon in every zone
(`crates/sim/world/tests/item_variety.rs`).

### Named uniques

A unique with `zones` or `monsters` drops only there (weight 3 against a unique found anywhere), from `min_ilvl` to
`max_ilvl`. A quest reward that names a unique ignores its sources.

| Unique                 | For         | From | Drops in                      | Or from            |
| ---------------------- | ----------- | ---- | ----------------------------- | ------------------ |
| The Kept Promise       | Warden      | 14   | Petalwood, Reedmarsh          |                    |
| Gall's Unwashed Nib    | Warden      | 40   | Cinderfell                    |                    |
| The Redline            | Warden      | 52   | Sanguine March                | Overdrawn Colossus   |
| The Eel-Wife's Lantern | Emberwright | 18   | Reedmarsh                     | Grandmother Blot   |
| The Still-Wet Brush    | Emberwright | 25   | Deepfir                       | Study of a Grief  |
| The Unfinished Hand    | Emberwright | 64   | Skyfell                       | Study of the Pumice       |
| Kitebreaker            | Strider     | 30   | Hoarwood                      | Gilt Kite            |
| Corvin's Burin         | Strider     | 42   | Cinderfell, Umberlea          | Varnam's Shroud      |
| Longshadow             | Strider     | 72   | Strawmere                     |                    |
| The First-Day Smock    | anyone      | 8    | Hearthmere                    | Heart of the Cellar |
| Odette's Thimble       | anyone      | 36   | Amberwood                     |                    |
| Pell's Margin Note     | anyone      | 90   | Silverbirch                   | The Pumice           |

### Sets

A set is three uniques naming one `item_sets.json` row; the row holds the bonuses (any `Effect`) and the pieces each
needs. The sim counts distinct worn pieces that are not broken and adds every bonus reached. No save or wire change:
a piece is a unique, and `set_id` is filled when it is saved.

| Set              | Studio, class         | From | Drops in                       | 2 pieces         | 3 pieces                     |
| ---------------- | --------------------- | ---- | ------------------------------ | ---------------- | ---------------------------- |
| The Long Walk    | none, anyone          | 12   | Larkmeadow, Petalwood, Saltreach | +8 % move speed | Haste after an Evade         |
| The Sepia Oath   | Sepia, Warden         | 40   | Cinderfell, Sanguine March     | +20 % armor      | barrier when badly hurt      |
| Graphite Layers  | Graphite, Strider     | 32   | Hoarwood, Bistrewood           | +6 % crit chance | crits shorten cooldowns      |
| The Clean Slate  | Chalk, Emberwright    | 26   | Deepfir, Skyfell               | +20 % regen      | Haste after a kill           |

The story fit: Studio sets drop where the story puts each Studio (Sepia's wall in Cinderfell, Graphite's outpost in
Bistrewood), and wear its creed in their flavour lines. A Studio does not lock the set: no Studio is a required pick.

### Worn on the figure

Seven slots are drawn: weapon, offhand, helm, chest, gloves, legs, boots (amulets and rings are too small to see).
Gear replaces the class kit's weapon, shield and hood; a hero with nothing worn keeps the kit.

- The room sends each avatar's appearance in `EntityInfo`: one `u16` a piece (`row | unique | tier | rarity`,
  `rb_sim_netcode::zone::appearance`), and sends it again when it changes. The high half of `EntityInfo.look` is a
  digest of it, so a client sees the change in the frame (the render contract stays v2).
- The client writes one outfit row of a small float texture per avatar, only when it changes. A frame allocates
  nothing: the figure carries the row number.
- A dropped item is drawn as itself (a unique names its row in its `EntityInfo`).

### Not done

- Market and mail views show a unique's flavour and set, not its power value (the REST item has no rolled value).
- The character-select preview and the `?world` demo hero keep the class kit.
- Vendor stock holds only the reference bases, and no recipe makes a new one. The tinker's gamble can give a
  regional base in its own zone.
- GPU cost of worn gear is not measured. It adds a part loop to the humanoid raymarch near each piece.

### Checking

```sh
pnpm check                                          # content rules: forms, bands, sources, sets
cargo test -p rb_sim_world --test item_variety      # drop tables and set bonuses (in apps/rust-api)
pnpm --filter web test:gear                         # every base and unique draws, tiers and rarities differ
node apps/web/tools/item-sheet.mjs                  # redraw docs/content/items-sheet.png (needs Chrome)
```
