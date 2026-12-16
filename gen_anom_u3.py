import hashlib, os

families = [
    (217, "Pool Halls", "pool", [
        ("Self-ringing drain basin", "acoustic", "Subtle", "PoolRippleRing"),
        ("Mirrored tile ceiling pool", "mirror", "Noticeable", "MirrorMonolith"),
        ("Still chlorine blue plinth", "optical", "Subtle", "DampTileSeam"),
        ("Suspended diving springboard", "gravity", "Noticeable", "HoverBridge"),
        ("Steam-lit porcelain lane", "optical", "Subtle", "RippleBasin"),
        ("Warm damp ceramic bench", "mystery", "Subtle", "EchoBenchRow"),
        ("Zero-wake lap buoy row", "temporal", "Subtle", "FloatStones"),
        ("Glass skimmer prism arch", "optical", "Noticeable", "PrismArch"),
        ("Echoing shower alcove frame", "mirror", "Noticeable", "SkyFrame"),
        ("Submerged white ladder flight", "gravity", "Subtle", "StairNowhere"),
        ("Distant pool whistle chime", "acoustic", "Subtle", "PoolRippleRing"),
        ("Inverted porcelain cups tower", "giant", "Noticeable", "GiantCups"),
    ]),
    (218, "Night Corridors", "corridor", [
        ("Humless amber wall sconce", "optical", "Subtle", "LoneLamp"),
        ("Receding brass doorknob row", "geometry", "Noticeable", "Colonnade"),
        ("Warm carpet tread drift", "temporal", "Subtle", "GazeShift"),
        ("Mirrored fire-exit alcove", "mirror", "Noticeable", "MirrorHall"),
        ("Halted brass wall pendulum", "temporal", "Subtle", "PendulumRing"),
        ("Neon exit arrow drifting left", "optical", "Noticeable", "NeonSignDrift"),
        ("Velvet-draped waiting chair", "mystery", "Subtle", "EchoBenchRow"),
        ("Half-lit key rack cabinet", "mystery", "Subtle", "FieldRadio"),
        ("Warm doorway into open sky", "optical", "Noticeable", "SkyFrame"),
        ("Tilted plaster wainscot seam", "geometry", "Subtle", "DampTileSeam"),
        ("Muted rotary phone booth", "mystery", "Noticeable", "PhoneBooth"),
        ("Monumental hotel brass key", "giant", "Intense", "GiantKey"),
    ]),
    (219, "Closed Mall", "mall", [
        ("Silent escalator brass comb", "kinetic", "Subtle", "StairNowhere"),
        ("Dry terrazzo fountain crown", "acoustic", "Subtle", "RippleBasin"),
        ("After-hours neon store arrow", "optical", "Noticeable", "NeonSignDrift"),
        ("Atrium glass skyframe bridge", "gravity", "Noticeable", "HoverBridge"),
        ("Empty velvet foodcourt booth", "mystery", "Subtle", "EchoBenchRow"),
        ("Chrome atrium palm silhouette", "material", "Subtle", "ChromeTree"),
        ("Mirrored kiosk shutter row", "mirror", "Noticeable", "MirrorMonolith"),
        ("Frozen skylight cloud beam", "optical", "Subtle", "GlassCurtain"),
        ("Giant porcelain coffee cups", "giant", "Intense", "GiantCups"),
        ("Resting mall clock steeple", "temporal", "Noticeable", "ClockTower"),
        ("Damp marble tile expansion joint", "material", "Subtle", "DampTileSeam"),
        ("Stacked glass display prism", "optical", "Noticeable", "PrismArch"),
    ]),
    (220, "School at Night", "school", [
        ("Chalk dust sunbeam column", "optical", "Subtle", "GlassCurtain"),
        ("Locked trophy cabinet glint", "mirror", "Subtle", "PrismArch"),
        ("Stopped hallway bell pendulum", "temporal", "Subtle", "ClockTower"),
        ("Row of waiting wooden desks", "mystery", "Subtle", "EchoBenchRow"),
        ("Waxed linoleum mirror pool", "mirror", "Noticeable", "ObsidianDisc"),
        ("After-hours exit lamp flicker", "optical", "Subtle", "NeonSignDrift"),
        ("Giant silver fountain fork", "giant", "Intense", "GiantFork"),
        ("Floating chalk sphere ring", "gravity", "Subtle", "HaloRings"),
        ("Tilted stairwell bannister", "geometry", "Noticeable", "MirrorStair"),
        ("Warm science specimen dome", "botanical", "Subtle", "TerrariumPlinth"),
        ("Staircase ending in ceiling", "geometry", "Noticeable", "StairNowhere"),
        ("Unanswered hall payphone", "mystery", "Noticeable", "PhoneBooth"),
    ]),
    (221, "Waiting Rooms", "waiting", [
        ("Ticking analog wall dial", "temporal", "Subtle", "ClockTower"),
        ("Even row of vinyl armchairs", "mystery", "Subtle", "EchoBenchRow"),
        ("Frosted glass partition frame", "mirror", "Subtle", "GlassCurtain"),
        ("Quiet tabletop water cooler", "acoustic", "Subtle", "PoolRippleRing"),
        ("Paper ticket dispenser spire", "mystery", "Subtle", "FieldRadio"),
        ("Muted fluorescent louver grid", "optical", "Subtle", "NeonSignDrift"),
        ("Open umbrella left by door", "giant", "Noticeable", "GiantUmbrella"),
        ("Mirrored coat-hook column", "mirror", "Noticeable", "MirrorMonolith"),
        ("Drifting queue stanchion belt", "kinetic", "Subtle", "GazeShift"),
        ("Porcelain saucer fountain", "material", "Subtle", "RippleBasin"),
        ("Low ceiling skylight opening", "optical", "Noticeable", "SkyFrame"),
        ("Tilted bronze intake sundial", "temporal", "Subtle", "SundialRing"),
    ]),
    (222, "Parking Levels", "garage", [
        ("Painted yellow ramp to mist", "geometry", "Noticeable", "StairNowhere"),
        ("Dripping concrete expansion joint", "acoustic", "Subtle", "DampTileSeam"),
        ("Spinning amber clearance bar", "kinetic", "Subtle", "NeonSignDrift"),
        ("Suspended concrete bridge span", "gravity", "Noticeable", "HoverBridge"),
        ("Echoing rain grate basin", "acoustic", "Subtle", "PoolRippleRing"),
        ("Silver mirror pillar on B3", "mirror", "Noticeable", "MirrorMonolith"),
        ("Flickering sodium bay halo", "optical", "Subtle", "HaloRings"),
        ("Parked brass-hubcap bicycle row", "mystery", "Subtle", "EchoBenchRow"),
        ("Tilted direction totem sign", "gaze", "Subtle", "GazeShift"),
        ("Menger concrete support cube", "geometry", "Intense", "MengerCube"),
        ("Rainwater obsidian puddle disc", "mirror", "Subtle", "ObsidianDisc"),
        ("Abandoned booth toll clock", "temporal", "Subtle", "ClockTower"),
    ]),
    (223, "Airport Gate 4AM", "airport", [
        ("Frozen departure board flap", "temporal", "Subtle", "NeonSignDrift"),
        ("Gated row of chrome benches", "mystery", "Subtle", "EchoBenchRow"),
        ("Runway beacon prism arch", "optical", "Noticeable", "PrismArch"),
        ("Jetbridge aperture mirror", "mirror", "Noticeable", "SkyFrame"),
        ("Glass curtain apron mist", "optical", "Subtle", "GlassCurtain"),
        ("Suspended steel luggage scale", "gravity", "Subtle", "PendulumRing"),
        ("Quiet concourse fountain ring", "acoustic", "Subtle", "PoolRippleRing"),
        ("Chrome conifer in planter", "material", "Subtle", "ChromeTree"),
        ("World-zone bronze clock row", "temporal", "Noticeable", "ClockTower"),
        ("Still wax floor horizon pool", "mirror", "Subtle", "ObsidianDisc"),
        ("Colossal folded travel umbrella", "giant", "Noticeable", "GiantUmbrella"),
        ("Mirrored boarding stair flight", "geometry", "Noticeable", "MirrorStair"),
    ]),
    (224, "Night Laundromat", "laundromat", [
        ("Synchronized glass drum portals", "kinetic", "Noticeable", "HaloRings"),
        ("Mint fluorescent tube sign", "optical", "Subtle", "NeonSignDrift"),
        ("Wet terrazzo soap seam", "material", "Subtle", "DampTileSeam"),
        ("Empty plastic folding bench", "mystery", "Subtle", "EchoBenchRow"),
        ("Warm coin-changer brass key", "giant", "Intense", "GiantKey"),
        ("Echoing floor drain ripple", "acoustic", "Subtle", "PoolRippleRing"),
        ("Glass payphone booth on corner", "mystery", "Noticeable", "PhoneBooth"),
        ("Stacked detergent porcelain cups", "giant", "Noticeable", "GiantCups"),
        ("Spinning wash timer clock", "temporal", "Subtle", "ClockTower"),
        ("Mirror column between dryers", "mirror", "Noticeable", "MirrorMonolith"),
        ("Steam curtain frosted window", "optical", "Subtle", "GlassCurtain"),
        ("Suspended coat-hanger arch", "gravity", "Subtle", "HoverBridge"),
    ]),
    (225, "Endless Stairwells", "stairwell", [
        ("Flight ascending past roof slab", "geometry", "Noticeable", "StairNowhere"),
        ("Mirrored landing handrail loop", "mirror", "Noticeable", "MirrorStair"),
        ("Resonant landing bell chime", "acoustic", "Subtle", "PendulumRing"),
        ("Damp concrete riser seam", "material", "Subtle", "DampTileSeam"),
        ("Suspended granite step bridge", "gravity", "Noticeable", "HoverBridge"),
        ("Amber stairwell exit arrow", "optical", "Subtle", "NeonSignDrift"),
        ("Dual-facing landing mirrors", "mirror", "Intense", "MirrorHall"),
        ("Hollow central shaft halo", "optical", "Noticeable", "HaloRings"),
        ("Inverted spiral watchtower", "gravity", "Intense", "InvertedSpire"),
        ("Basalt Menger landing block", "geometry", "Intense", "MengerCube"),
        ("Half-turn bench on floor 17", "mystery", "Subtle", "EchoBenchRow"),
        ("Still clock above fire door", "temporal", "Subtle", "ClockTower"),
    ]),
    (226, "Office After Hours", "office", [
        ("Humming glass cubicle maze", "mirror", "Noticeable", "MirrorHall"),
        ("Blue monitor light partition", "optical", "Subtle", "GlassCurtain"),
        ("Empty conference row seating", "mystery", "Subtle", "EchoBenchRow"),
        ("Stopped lobby wall clock", "temporal", "Subtle", "ClockTower"),
        ("Chrome atrium ficus tree", "material", "Subtle", "ChromeTree"),
        ("Giant steel paperclip fork", "giant", "Intense", "GiantFork"),
        ("Water-cooler ripple ring", "acoustic", "Subtle", "PoolRippleRing"),
        ("Suspended skybridge walkway", "gravity", "Noticeable", "HoverBridge"),
        ("Damp carpet seam in hall", "material", "Subtle", "DampTileSeam"),
        ("Green exit sign drifting haze", "optical", "Subtle", "NeonSignDrift"),
        ("Open stairwell without top floor", "geometry", "Noticeable", "StairNowhere"),
        ("Gaze-turning marble bust plinth", "gaze", "Subtle", "GazeShift"),
    ]),
    (227, "Rooftop Dawn", "rooftop", [
        ("Wind-humming copper vents", "acoustic", "Subtle", "PendulumRing"),
        ("Rainwater tar mirror basin", "mirror", "Subtle", "ObsidianDisc"),
        ("Suspended steel catwalk span", "gravity", "Noticeable", "HoverBridge"),
        ("Damp parapet coping seam", "material", "Subtle", "DampTileSeam"),
        ("Free-standing skyline doorway", "optical", "Noticeable", "SkyFrame"),
        ("Solar tank prism reflection", "optical", "Subtle", "PrismArch"),
        ("Cooling-tower mist halo rings", "optical", "Noticeable", "HaloRings"),
        ("Empty wooden folding chairs", "mystery", "Subtle", "EchoBenchRow"),
        ("Tilted antenna sundial ring", "temporal", "Subtle", "SundialRing"),
        ("Glass penthouse stair to clouds", "geometry", "Noticeable", "MirrorStair"),
        ("Rooftop water tank bell", "temporal", "Subtle", "ClockTower"),
        ("Giant sewing-needle lightning rod", "giant", "Intense", "GiantNeedle"),
    ]),
    (228, "Empty Suburbia", "suburbia", [
        ("Glowing dusk porch phone booth", "mystery", "Noticeable", "PhoneBooth"),
        ("Identical mailbox mirror row", "gaze", "Subtle", "GazeShift"),
        ("Untouched picnic on damp lawn", "mystery", "Subtle", "FieldPicnic"),
        ("Inverted white-siding bungalow", "gravity", "Intense", "InvertedHouse"),
        ("Chrome silver oak on cul-de-sac", "material", "Subtle", "ChromeTree"),
        ("Drainage grate ripple puddle", "acoustic", "Subtle", "PoolRippleRing"),
        ("Damp sidewalk slab seam", "material", "Subtle", "DampTileSeam"),
        ("Row of silent park benches", "mystery", "Subtle", "EchoBenchRow"),
        ("Warm streetlamp prism halo", "optical", "Subtle", "PrismArch"),
        ("Mailbox key monument on curb", "giant", "Intense", "GiantKey"),
        ("Gable door opening onto sky", "mirror", "Noticeable", "SkyFrame"),
        ("Staircase climbing oak canopy", "geometry", "Noticeable", "StairNowhere"),
    ]),
]

park_fams = [
    (229, "Fog Playground", "playground"),
    (230, "Endless Lawn", "lawn"),
    (231, "Night Fountain Plaza", "fountain"),
    (232, "Carousel at Dusk", "carousel"),
    (233, "Paddle Boat Pond", "pond"),
    (234, "Empty Sports Park", "sports"),
    (235, "Rainy Park Pavilion", "pavilion"),
    (236, "Winter Silent Park", "winterpark"),
]

park_templates = [
    ("Silent swing-set pendulum arc", "kinetic", "Subtle", "PendulumRing"),
    ("Damp stone fountain ripple basin", "acoustic", "Subtle", "PoolRippleRing"),
    ("Evenly spaced empty park benches", "mystery", "Subtle", "EchoBenchRow"),
    ("Chrome ornamental willow tree", "material", "Subtle", "ChromeTree"),
    ("Misty bronze park sundial", "temporal", "Subtle", "SundialRing"),
    ("Damp curbstone moss seam", "material", "Subtle", "DampTileSeam"),
    ("Suspended wooden footbridge", "gravity", "Noticeable", "HoverBridge"),
    ("Gaze-shifting iron lamppost", "gaze", "Subtle", "GazeShift"),
    ("Glass pavilion mist prism arch", "optical", "Noticeable", "PrismArch"),
    ("Black rainwater reflection pond", "mirror", "Subtle", "ObsidianDisc"),
    ("Empty picnic table with thermos", "mystery", "Subtle", "FieldPicnic"),
    ("Quiet corner park telephone box", "mystery", "Noticeable", "PhoneBooth"),
]

extra_fams = [
    (237, "Colossal Chess Valley", "chess", [
        ("Shifting marble pawn colonnade", "gaze", "Noticeable", "ChessColumnShift"),
        ("Obsidian king reflection disc", "mirror", "Subtle", "ObsidianDisc"),
        ("Drifting checkered stone bridge", "gravity", "Noticeable", "HoverBridge"),
        ("Ivory knight stairwell flight", "geometry", "Noticeable", "MirrorStair"),
        ("Bronze chess-timer steeple", "temporal", "Noticeable", "ClockTower"),
        ("Monumental wooden reading chair", "giant", "Intense", "GiantChair"),
        ("Chessboard stone seam mist", "material", "Subtle", "DampTileSeam"),
        ("Twin mirrored rook obelisks", "mirror", "Intense", "MirrorHall"),
        ("Orbiting alabaster queen ring", "optical", "Noticeable", "HaloRings"),
        ("Gaze-turning bishop monolith", "gaze", "Subtle", "GazeShift"),
        ("Carved mahogany table terrace", "mystery", "Subtle", "EchoBenchRow"),
        ("Glass marble bishop sphere", "giant", "Noticeable", "GiantMarble"),
    ]),
    (238, "Boxwood Pebble Shore", "chess_tiny", [
        ("Boxwood knight drifting row", "gaze", "Subtle", "ChessColumnShift"),
        ("Pocket sundial in wet sand", "temporal", "Subtle", "SundialRing"),
        ("Shell-and-pebble ripple tide", "acoustic", "Subtle", "PoolRippleRing"),
        ("Giant sewing pin beacon mast", "giant", "Intense", "GiantNeedle"),
        ("Stacked porcelain teacup reef", "giant", "Intense", "GiantCups"),
        ("Chrome driftwood tree crown", "material", "Subtle", "ChromeTree"),
        ("Wet sandstone board seam", "material", "Subtle", "DampTileSeam"),
        ("Prism fog arch over pebbles", "optical", "Noticeable", "PrismArch"),
        ("Driftwood stair into sea mist", "geometry", "Noticeable", "StairNowhere"),
        ("Terrarium glass pawn plinth", "botanical", "Subtle", "TerrariumPlinth"),
        ("Standing tide-pool horizon glass", "mirror", "Noticeable", "SkyFrame"),
        ("Colossal brass tournament key", "giant", "Intense", "GiantKey"),
    ]),
    (239, "Two-Scale Chessboard", "chess_mixed", [
        ("Towering onyx king beside pawnhill", "gaze", "Noticeable", "ChessColumnShift"),
        ("Halted double-dial match clock", "temporal", "Noticeable", "ClockTower"),
        ("Mirrored marble tile corridor", "mirror", "Intense", "MirrorHall"),
        ("Floating travertine rank span", "gravity", "Noticeable", "HoverBridge"),
        ("Giant cobalt player marble", "giant", "Noticeable", "GiantMarble"),
        ("Inlaid wooden spectator bench", "mystery", "Subtle", "EchoBenchRow"),
        ("Spiral knight crystal spire", "geometry", "Noticeable", "FractalCrystalSpire"),
        ("Brass gyroscope chess crown", "kinetic", "Subtle", "PendulumRing"),
        ("Warm lantern oak pawn tree", "material", "Subtle", "LanternTree"),
        ("Open square skyward threshold", "mirror", "Noticeable", "SkyFrame"),
        ("Damp travertine square groove", "material", "Subtle", "DampTileSeam"),
        ("Menger carved stone castle rook", "geometry", "Intense", "MengerCube"),
    ]),
    (240, "Ringed Giant Reach", "space", [
        ("Tilted ice-dust ring halo", "gravity", "Noticeable", "GravityOrbitalRing"),
        ("Drifting crystal moonlet ring", "optical", "Subtle", "HaloRings"),
        ("Silent metallic probe beacon", "acoustic", "Subtle", "PendulumRing"),
        ("Obsidian zero-g horizon lens", "mirror", "Subtle", "ObsidianDisc"),
        ("Floating basalt asteroid arch", "gravity", "Noticeable", "HoverBridge"),
        ("Refracted ringlight prism gate", "optical", "Noticeable", "PrismArch"),
        ("Frozen orbital ice-spray arc", "temporal", "Subtle", "RippleBasin"),
        ("Mirror sail drifting in vacuum", "mirror", "Noticeable", "MirrorMonolith"),
        ("Bronze astrolabe meridian ring", "temporal", "Subtle", "SundialRing"),
        ("Polyhedral satellite cage", "geometry", "Noticeable", "FractalCrystalSpire"),
        ("Gaze-rotating relay buoy", "gaze", "Subtle", "GazeShift"),
        ("Giant brass observatory key", "giant", "Intense", "GiantKey"),
    ]),
    (241, "Binary Nebula Expanse", "space", [
        ("Twin-star orbital dust torus", "gravity", "Noticeable", "GravityOrbitalRing"),
        ("Iridescent nebula prism veil", "optical", "Noticeable", "PrismArch"),
        ("Chromatic dust ribbon arc", "optical", "Subtle", "SkyMod"),
        ("Drifting brass astrolabe gyro", "kinetic", "Subtle", "PendulumRing"),
        ("Floating silver mirror monolith", "mirror", "Noticeable", "MirrorMonolith"),
        ("Nested crystalline pulsar spire", "geometry", "Noticeable", "FractalCrystalSpire"),
        ("Starlight bench on asteroid dock", "mystery", "Subtle", "EchoBenchRow"),
        ("Menger zero-g relay cube", "geometry", "Intense", "MengerCube"),
        ("Obsidian gravity-lens sphere", "mirror", "Subtle", "GiantMarble"),
        ("Suspended plasma halo array", "optical", "Noticeable", "HaloRings"),
        ("Stairway carved across hull", "geometry", "Noticeable", "StairNowhere"),
        ("Sky-window frame in deep void", "mirror", "Noticeable", "SkyFrame"),
    ]),
    (242, "Ice-Moon Archipelago", "space", [
        ("Sub-zero tidal ring belt", "gravity", "Noticeable", "GravityOrbitalRing"),
        ("Crystalline methane geyser spire", "optical", "Noticeable", "FractalCrystalSpire"),
        ("Silvered cryogenic ridge arch", "optical", "Subtle", "PrismArch"),
        ("Floating glacier stone bridge", "gravity", "Noticeable", "HoverBridge"),
        ("Zero-g specular ice stair", "geometry", "Noticeable", "MirrorStair"),
        ("Pendulum ice-core magnetometer", "kinetic", "Subtle", "PendulumRing"),
        ("Smooth black nitrogen lake disc", "mirror", "Subtle", "ObsidianDisc"),
        ("Chime-ring orbital ice buoy", "acoustic", "Subtle", "PoolRippleRing"),
        ("Brass lunar meridian sundial", "temporal", "Subtle", "SundialRing"),
        ("Gaze-turning basalt monolith", "gaze", "Subtle", "GazeShift"),
        ("Menger frost-carved relay", "geometry", "Intense", "MengerCube"),
        ("Mirrored crater lookout frame", "mirror", "Noticeable", "SkyFrame"),
    ]),
    (243, "Paper-Score Symphony", "paper_score", [
        ("Ascending parchment treble spiral", "acoustic", "Noticeable", "PaperNoteSpiral"),
        ("Folded paper music stand row", "mystery", "Subtle", "EchoBenchRow"),
        ("Swinging brass metronome tower", "temporal", "Noticeable", "ClockTower"),
        ("Ink-stamped staff bridge span", "gravity", "Noticeable", "HoverBridge"),
        ("Gilt tuning-fork spire array", "giant", "Intense", "GiantFork"),
        ("Origami folded staircase", "geometry", "Noticeable", "MirrorStair"),
        ("Resonant paper drum basin", "acoustic", "Subtle", "PoolRippleRing"),
        ("Rotating clef brass pendulum", "kinetic", "Subtle", "PendulumRing"),
        ("Cut-paper window onto sky", "mirror", "Noticeable", "SkyFrame"),
        ("Cream-parchment ink sundial", "temporal", "Subtle", "SundialRing"),
        ("Floating sheet-music halo rings", "optical", "Noticeable", "HaloRings"),
        ("Warm brass violin scroll arch", "geometry", "Noticeable", "BrassGearArch"),
    ]),
    (244, "Grand Architecture Capital", "architecture", [
        ("Buttressed limestone sky arch", "geometry", "Noticeable", "GothicSpireArch"),
        ("Colonnade shifting between blinks", "gaze", "Subtle", "ChessColumnShift"),
        ("Mirrored marble portico twin", "mirror", "Intense", "MirrorHall"),
        ("Sunlit oculus prism fountain", "optical", "Noticeable", "PrismArch"),
        ("Suspended travertine loggia", "gravity", "Noticeable", "HoverBridge"),
        ("Damp travertine plaza joint", "material", "Subtle", "DampTileSeam"),
        ("Astronomical plaza clock tower", "temporal", "Noticeable", "ClockTower"),
        ("Stone amphitheater bench row", "mystery", "Subtle", "EchoBenchRow"),
        ("Cantilevered spiral stone stair", "geometry", "Noticeable", "MirrorStair"),
        ("Obsidian reflecting pool basin", "mirror", "Subtle", "ObsidianDisc"),
        ("Carved stone armchair monument", "giant", "Intense", "GiantChair"),
        ("Bronze plaza meridian dial", "temporal", "Subtle", "SundialRing"),
    ]),
    (245, "Clockwork Grand City", "clockwork", [
        ("Meshed brass escapement arch", "kinetic", "Noticeable", "BrassGearArch"),
        ("Swinging heavy boulevard bob", "kinetic", "Noticeable", "ClockworkPendulum"),
        ("Gilt observatory clock tower", "temporal", "Noticeable", "ClockTower"),
        ("Chrome gear-tooth cypress grove", "material", "Subtle", "ChromeTree"),
        ("Balanced brass viaduct bridge", "gravity", "Noticeable", "HoverBridge"),
        ("Giant brass winding key", "giant", "Intense", "GiantKey"),
        ("Spiral brass chime ring stack", "acoustic", "Subtle", "PaperNoteSpiral"),
        ("Mirrored barometer tower face", "mirror", "Noticeable", "MirrorMonolith"),
        ("Wrought-iron waiting bench row", "mystery", "Subtle", "EchoBenchRow"),
        ("Bronze sidewalk compass dial", "temporal", "Subtle", "SundialRing"),
        ("Helical clockwork watchtower", "geometry", "Noticeable", "GothicSpireArch"),
        ("Menger brass counterweight cube", "geometry", "Intense", "MengerCube"),
    ]),
    (246, "Dieselpunk Iron Harbor", "dieselpunk", [
        ("Riveted iron drawbridge arc", "gravity", "Noticeable", "HoverBridge"),
        ("Gantry steel pendulum crane", "kinetic", "Noticeable", "ClockworkPendulum"),
        ("Hissing steam-condenser basin", "acoustic", "Subtle", "PoolRippleRing"),
        ("Oily harbor obsidian slick", "mirror", "Subtle", "ObsidianDisc"),
        ("Amber dockside neon direction", "optical", "Noticeable", "NeonSignDrift"),
        ("Damp cast-iron quay plate", "material", "Subtle", "DampTileSeam"),
        ("Meshed crane flywheel crown", "kinetic", "Noticeable", "BrassGearArch"),
        ("Cast-iron pier bench row", "mystery", "Subtle", "EchoBenchRow"),
        ("Harbor tide-bell clock monolith", "temporal", "Noticeable", "ClockTower"),
        ("Giant steel shipwright fork", "giant", "Intense", "GiantFork"),
        ("Riveted stair rising into fog", "geometry", "Noticeable", "StairNowhere"),
        ("Unattended wharf telephone box", "mystery", "Noticeable", "PhoneBooth"),
    ]),
    (247, "Solarpunk Canopy Spire", "solarpunk", [
        ("Photovoltaic glass leaf canopy", "botanical", "Noticeable", "SolarpunkGlassLeaf"),
        ("Water-terrace acoustic basin", "acoustic", "Subtle", "PoolRippleRing"),
        ("Timber-and-glass skyway bridge", "gravity", "Noticeable", "HoverBridge"),
        ("Prismatic heliostat sky arch", "optical", "Noticeable", "PrismArch"),
        ("Botanical glass terrarium plinth", "botanical", "Subtle", "TerrariumPlinth"),
        ("Helical greenhouse garden tower", "geometry", "Noticeable", "GothicSpireArch"),
        ("Wind-chime brass ring grove", "kinetic", "Subtle", "PendulumRing"),
        ("Bamboo bench row under mist", "mystery", "Subtle", "EchoBenchRow"),
        ("Living moss stone plaza seam", "material", "Subtle", "DampTileSeam"),
        ("Sundial mirror garden terrace", "temporal", "Subtle", "SundialRing"),
        ("Porcelain rain-harvester cups", "giant", "Intense", "GiantCups"),
        ("Mirrored solar-thermal tower", "mirror", "Noticeable", "MirrorMonolith"),
    ]),
    (248, "Mandelbulb Spire", "fractal", [
        ("Self-similar basalt spire cusp", "geometry", "Noticeable", "FractalCrystalSpire"),
        ("Recursive Menger stone arch", "geometry", "Intense", "MengerCube"),
        ("Orbit-trap iridescent prism", "optical", "Noticeable", "PrismArch"),
        ("Infinite opposing mirror hall", "mirror", "Intense", "MirrorHall"),
        ("Scale-shifting stone column", "gaze", "Noticeable", "ChessColumnShift"),
        ("Quarter-turn helical stair", "geometry", "Noticeable", "MirrorStair"),
        ("Suspended golden-ratio rings", "optical", "Noticeable", "HaloRings"),
        ("Julia-petal metallic tree", "material", "Subtle", "ChromeTree"),
        ("Nested brass astrolabe gear", "kinetic", "Subtle", "BrassGearArch"),
        ("Recursive acoustic echo ring", "acoustic", "Subtle", "PaperNoteSpiral"),
        ("Obsidian bulb horizon disc", "mirror", "Subtle", "ObsidianDisc"),
        ("Fractured gothic stone arch", "geometry", "Noticeable", "GothicSpireArch"),
    ]),
]

all_entries = []
nid = 377

def emit(fam_id, fam_name, tag, title, cat, intensity, effect):
    global nid
    incomp = []
    if nid % 24 == 0:
        incomp = [nid - 1]
    elif nid % 24 == 23:
        incomp = [nid + 1]
    leak_ok = "true" if effect not in ("GazeShift", "SkyMod") else "false"
    all_entries.append((nid, fam_id, f"{title} ({tag})", cat, intensity, leak_ok, incomp, effect))
    nid += 1

for fid, fname, ftag, rows in families:
    for title, cat, intensity, effect in rows:
        emit(fid, fname, ftag, title, cat, intensity, effect)

for fid, fname, ftag in park_fams:
    for title, cat, intensity, effect in park_templates:
        emit(fid, fname, ftag, title, cat, intensity, effect)

for fid, fname, ftag, rows in extra_fams:
    for title, cat, intensity, effect in rows:
        emit(fid, fname, ftag, title, cat, intensity, effect)

assert len(all_entries) == 384, len(all_entries)
assert all_entries[0][0] == 377 and all_entries[-1][0] == 760

lines = ["(", "    version: 1,", "    anomalies: ["]
cur_fam = None
for aid, fid, name, cat, intensity, leak_ok, incomp, effect in all_entries:
    if fid != cur_fam:
        cur_fam = fid
        lines.append(f"        // F-{fid}")
    for bad in ("memory_window", "window_onto_home", "window_home", "mother", "home"):
        assert bad not in name.lower() and bad not in cat.lower() and bad not in effect.lower(), (aid, name)
    inc_str = "[" + ", ".join(str(x) for x in incomp) + "]"
    lines.append(
        f'        (id: {aid}, name: "{name}", category: "{cat}", intensity: {intensity}, leak_ok: {leak_ok}, incompatible: {inc_str}, effect: "{effect}"),'
    )
lines.append("    ],")
lines.append(")")
text = "\n".join(lines) + "\n"
out_path = os.path.join(os.environ["LOCALAPPDATA"], "UNFOUND-Expansion", "anomalies_upgrade3.ron")
with open(out_path, "w", encoding="utf-8", newline="\n") as f:
    f.write(text)
h = hashlib.sha256(text.encode("utf-8")).hexdigest()
print(f"WROTE {len(all_entries)} entries -> {out_path} sha256={h}")

