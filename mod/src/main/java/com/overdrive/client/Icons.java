package com.overdrive.client;

import net.minecraft.client.gui.GuiGraphics;

import java.util.HashMap;
import java.util.Map;

/** Simple 8x8 pixel icons ('#' = main colour, '+' = purple accent). */
public final class Icons {
	private Icons() {}

	private static final Map<String, String[]> ICONS = new HashMap<>();

	private static void add(String name, String... rows) {
		ICONS.put(name, rows);
	}

	static {
		add("gauge",
				"..####..",
				".#....#.",
				"#.....##",
				"#....#.#",
				"#..##..#",
				"#..##..#",
				".#....#.",
				"........");
		add("mouse",
				"..####..",
				".#.#..#.",
				".#.#..#.",
				".######.",
				".#....#.",
				".#....#.",
				"..####..",
				"........");
		add("key",
				"########",
				"#......#",
				"#.#..#.#",
				"#.#..#.#",
				"#.####.#",
				"#.#..#.#",
				"#......#",
				"########");
		add("pin",
				"..####..",
				".#....#.",
				".#.++.#.",
				".#.++.#.",
				"..#..#..",
				"..#..#..",
				"...##...",
				"........");
		add("compass",
				"..####..",
				".#.++.#.",
				"#..++..#",
				"#.####.#",
				"#.####.#",
				"#..##..#",
				".#.##.#.",
				"..####..");
		add("food",
				"....###.",
				"...#####",
				"...#####",
				"..#####.",
				".###....",
				"##......",
				"#.......",
				"........");
		add("signal",
				"........",
				"......##",
				"......##",
				"....####",
				"....####",
				"..######",
				"########",
				"........");
		add("clock",
				"..####..",
				".#....#.",
				"#...#..#",
				"#...#..#",
				"#...##.#",
				"#......#",
				".#....#.",
				"..####..");
		add("chip",
				".#.#.#..",
				"#######.",
				".#+++#..",
				"##+++##.",
				".#+++#..",
				"#######.",
				".#.#.#..",
				"........");
		add("shield",
				"########",
				"#..++..#",
				"#..++..#",
				"#++++++#",
				".#.++.#.",
				".#.++.#.",
				"..#..#..",
				"...##...");
		add("potion",
				"...##...",
				"...##...",
				"..#..#..",
				".#....#.",
				"#++++++#",
				"#++++++#",
				".#++++#.",
				"..####..");
		add("heart",
				".##..##.",
				"########",
				"########",
				"########",
				".######.",
				"..####..",
				"...##...",
				"........");
		add("star",
				"...##...",
				"...##...",
				"########",
				".######.",
				"..####..",
				".##..##.",
				"##....##",
				"........");
		add("box",
				"........",
				".######.",
				"#......#",
				"########",
				"#..++..#",
				"#......#",
				"#......#",
				"########");
		add("arrow",
				".....###",
				"......##",
				".....#.#",
				"....#...",
				"...#....",
				"+.#.....",
				".#......",
				"+.+.....");
		add("totem",
				"..####..",
				".#+##+#.",
				".######.",
				"..####..",
				"########",
				"..####..",
				"..#..#..",
				"..####..");
		add("rotate",
				"..####..",
				".#....##",
				"#....###",
				"#.......",
				"#.......",
				"#......#",
				".#....#.",
				"..####..");
		add("run",
				"....##..",
				"....##..",
				"..####..",
				".#.##.#.",
				"...##...",
				"..#..#..",
				".#....#.",
				"#......#");
		add("sword",
				"......##",
				".....###",
				"....###.",
				"#..###..",
				".+###...",
				"..++....",
				".#..+...",
				"#.......");
		add("calendar",
				".#....#.",
				"########",
				"#......#",
				"########",
				"#......#",
				"#.++.#.#",
				"#......#",
				"########");
		add("leaf",
				"..####..",
				".######.",
				"########",
				"########",
				".######.",
				"...++...",
				"...++...",
				"..++++..");
		add("sun",
				"#..##..#",
				".#....#.",
				"..####..",
				"#.####.#",
				"#.####.#",
				"..####..",
				".#....#.",
				"#..##..#");
		add("cloud",
				"........",
				"...##...",
				"..####..",
				".######.",
				"########",
				"########",
				"........",
				".+.+.+..");
		add("server",
				"########",
				"#+#....#",
				"########",
				"........",
				"########",
				"#+#....#",
				"########",
				"........");
		add("people",
				".##..##.",
				".##..##.",
				"........",
				"###..###",
				"###..###",
				"###..###",
				"#.#..#.#",
				"........");
		add("person",
				"...##...",
				"..####..",
				"...##...",
				".######.",
				"#.####.#",
				"..####..",
				"..#..#..",
				"..#..#..");
		add("eye",
				"........",
				"..####..",
				".#....#.",
				"#..++..#",
				"#..++..#",
				".#....#.",
				"..####..",
				"........");
		add("grid",
				"###.###.",
				"#.#.#.#.",
				"###.###.",
				"........",
				"###.###.",
				"#.#.#.#.",
				"###.###.",
				"........");
		add("portal",
				"########",
				"#++++++#",
				"#+....+#",
				"#+....+#",
				"#+....+#",
				"#+....+#",
				"#++++++#",
				"########");
		add("zoom",
				".####...",
				"#....#..",
				"#.++.#..",
				"#.++.#..",
				".####...",
				".....#..",
				"......#.",
				".......#");
		add("bulb",
				"..####..",
				".#....#.",
				"#..++..#",
				"#..++..#",
				".#....#.",
				"..####..",
				"..####..",
				"...##...");
		add("cross",
				"...##...",
				"...##...",
				"........",
				"##.++.##",
				"##.++.##",
				"........",
				"...##...",
				"...##...");
		add("monitor",
				"########",
				"#......#",
				"#.++++.#",
				"#......#",
				"########",
				"...##...",
				"..####..",
				"........");
		add("globe",
				"..####..",
				".#.##.#.",
				"#..##..#",
				"########",
				"#..##..#",
				"#..##..#",
				".#.##.#.",
				"..####..");
		add("bolt",
				"....###.",
				"...###..",
				"..###...",
				".######.",
				"...###..",
				"..###...",
				".##.....",
				"#.......");
		add("bubble",
				"........",
				"..##....",
				".#..#...",
				".#..#.#.",
				"..##.#.#",
				".....#.#",
				"..#...#.",
				".#.#....");
		add("fall",
				"...##...",
				"...##...",
				"...##...",
				"...##...",
				"#..##..#",
				".#.##.#.",
				"..####..",
				"...##...");
		add("pearl",
				"..####..",
				".#++++#.",
				"#++##++#",
				"#+####+#",
				"#+####+#",
				"#++##++#",
				".#++++#.",
				"..####..");
		add("apple",
				"....#...",
				"...#....",
				".##.##..",
				"#######.",
				"#######.",
				"#######.",
				".#####..",
				"..#.#...");
		add("rocket",
				"......##",
				".....###",
				"....###.",
				"...+##..",
				"..+++...",
				".#.+....",
				"#.#.....",
				".#......");
		add("skull",
				".######.",
				"########",
				"#..##..#",
				"#..##..#",
				"########",
				".##..##.",
				".######.",
				".#.##.#.");
		add("hitbox",
				"########",
				"#......#",
				"#..++..#",
				"#.++++.#",
				"#.++++.#",
				"#..++..#",
				"#......#",
				"########");
		add("palette",
				"..####..",
				".#+..+#.",
				"#......#",
				"#.+....#",
				"#....###",
				"#...#...",
				".#..#...",
				"..##....");
		add("pencil",
				"......##",
				".....#.#",
				"....#.#.",
				"...#.#..",
				"..#.#...",
				".#.#....",
				"#+#.....",
				"++......");
		add("sliders",
				"..#.....",
				"########",
				"..#.....",
				".....#..",
				"########",
				".....#..",
				".#......",
				"########");
		add("info",
				"..####..",
				".#....#.",
				"#..##..#",
				"#......#",
				"#..##..#",
				"#..##..#",
				".#....#.",
				"..####..");
		add("search",
				".####...",
				"#....#..",
				"#....#..",
				"#....#..",
				".####...",
				".....#..",
				"......#.",
				".......#");
	}

	/** Which icon each menu item uses. */
	public static String forModule(String id) {
		return switch (id) {
			case "fps" -> "gauge";
			case "cps" -> "mouse";
			case "keystrokes" -> "key";
			case "coords" -> "pin";
			case "direction", "compass" -> "compass";
			case "saturation" -> "food";
			case "ping" -> "signal";
			case "clock", "session", "game_time" -> "clock";
			case "memory" -> "chip";
			case "armour", "armour_points" -> "shield";
			case "potions" -> "potion";
			case "health" -> "heart";
			case "xp" -> "star";
			case "held" -> "box";
			case "arrows" -> "arrow";
			case "totems" -> "totem";
			case "rotation" -> "rotate";
			case "speed", "movement", "toggle_sprint" -> "run";
			case "cooldown" -> "sword";
			case "date", "day" -> "calendar";
			case "biome" -> "leaf";
			case "light" -> "sun";
			case "weather" -> "cloud";
			case "server" -> "server";
			case "players" -> "people";
			case "entities" -> "person";
			case "looking_at" -> "eye";
			case "chunk" -> "grid";
			case "nether_coords" -> "portal";
			case "zoom" -> "zoom";
			case "fullbright" -> "bulb";
			case "crosshair" -> "cross";
			case "absorption", "target_health", "auto_respawn" -> "heart";
			case "air" -> "bubble";
			case "fall", "vspeed" -> "fall";
			case "offhand" -> "box";
			case "held_durability", "reach", "combo" -> "sword";
			case "pearls" -> "pearl";
			case "gapples", "food_count" -> "apple";
			case "fireworks" -> "rocket";
			case "blocks", "chunks" -> "grid";
			case "difficulty" -> "skull";
			case "gamemode", "toggle_sneak" -> "person";
			case "dimension" -> "portal";
			case "brand" -> "server";
			case "frametime" -> "gauge";
			case "stopwatch" -> "clock";
			case "no_bobbing" -> "eye";
			case "cinematic" -> "hitbox";
			default -> "star";
		};
	}

	public static String forCategory(String category) {
		return switch (category) {
			case HudModule.HUD -> "monitor";
			case HudModule.PLAYER -> "person";
			case HudModule.WORLD -> "globe";
			case HudModule.FEATURES -> "bolt";
			default -> "grid";
		};
	}

	/** Draws an icon at x,y with each pixel `scale` GUI pixels big (8 * scale wide). */
	public static void draw(GuiGraphics g, String name, int x, int y, int scale, int color, int accent) {
		String[] rows = ICONS.getOrDefault(name, ICONS.get("star"));
		for (int r = 0; r < rows.length; r++) {
			String row = rows[r];
			int c = 0;
			while (c < row.length()) {
				char ch = row.charAt(c);
				if (ch == '.') {
					c++;
					continue;
				}
				int start = c;
				while (c < row.length() && row.charAt(c) == ch) c++;
				int col = ch == '+' ? accent : color;
				g.fill(x + start * scale, y + r * scale, x + c * scale, y + (r + 1) * scale, col);
			}
		}
	}
}
