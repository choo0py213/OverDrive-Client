package com.overdrive.client;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.gui.GuiGraphics;

import java.nio.file.Files;
import java.nio.file.Path;

/** OverDrive colours (ARGB), the colour themes you can pick, and small drawing helpers. */
public final class Theme {
	// current colours (change when you pick a theme). PINK = accent, PURPLE = second accent.
	public static int PINK = 0xFFF07CD8;
	public static int PURPLE = 0xFFB35CF2;
	public static int TEXT = 0xFFF2ECFA;
	public static int MUTED = 0xFF9C8DB5;
	public static int BOX = 0x8C140B24;
	public static int BOX_ON = 0xCCB35CF2;
	public static int PANEL = 0xF01A1029;
	public static int PANEL2 = 0xFF2A1C40;
	public static int PANEL3 = 0xFF3A2858;
	public static boolean LIGHT = false;

	/** One colour theme. */
	public record Preset(String name, int accent, int accent2, int text, int muted, int box, int panel, int panel2, int panel3, boolean light) {}

	public static final Preset[] PRESETS = {
			new Preset("OverDrive", 0xFFF07CD8, 0xFFB35CF2, 0xFFF2ECFA, 0xFF9C8DB5, 0x8C140B24, 0xF01A1029, 0xFF2A1C40, 0xFF3A2858, false),
			new Preset("Midnight", 0xFF5AA9FF, 0xFF6D5CFF, 0xFFF0F4FF, 0xFF8C9AB8, 0x8C0A1020, 0xF00E1424, 0xFF1A2236, 0xFF26304A, false),
			new Preset("Minecraft Dark", 0xFF62D34A, 0xFF3E9A2A, 0xFFEDEDED, 0xFFA0A0A0, 0x8C101010, 0xF0222222, 0xFF313131, 0xFF424242, false),
			new Preset("Emerald", 0xFF2EE6A6, 0xFF12A37A, 0xFFEAFBF4, 0xFF86B3A3, 0x8C06140F, 0xF00A1A15, 0xFF123026, 0xFF1B4234, false),
			new Preset("Crimson", 0xFFFF5A6E, 0xFFC2335A, 0xFFFFF0F2, 0xFFB88F96, 0x8C1A080C, 0xF01C0C10, 0xFF2E161C, 0xFF42202A, false),
			new Preset("Light", 0xFF8A4DFF, 0xFFD45CE6, 0xFF1E1530, 0xFF6E6280, 0xA0F4F0FA, 0xF4F4F0FA, 0xFFE4DCF0, 0xFFD3C7E6, true),
	};

	/** Accent colours you can put on any theme (-1 = the theme's own). */
	public static final int[] ACCENTS = {0xFFF07CD8, 0xFFB35CF2, 0xFF5AA9FF, 0xFF3FD8E8, 0xFF62D34A, 0xFFFFC94A, 0xFFFF8A3D, 0xFFFF5A6E};

	/** What you picked (saved in config/overdrive-theme.json). */
	public static final class Saved {
		public int theme = 0;
		public int accent = -1;
		public boolean animations = true;
		public boolean dim = true;
	}

	public static Saved saved = new Saved();
	private static final Gson GSON = new GsonBuilder().setPrettyPrinting().create();

	private Theme() {}

	private static Path file() {
		return FabricLoader.getInstance().getConfigDir().resolve("overdrive-theme.json");
	}

	public static void load() {
		try {
			Path f = file();
			if (Files.exists(f)) {
				Saved s = GSON.fromJson(Files.readString(f), Saved.class);
				if (s != null) saved = s;
			}
		} catch (Exception e) {
			OverDriveClient.LOG.warn("Couldn't read overdrive-theme.json", e);
		}
		apply();
	}

	public static void save() {
		try {
			Files.createDirectories(file().getParent());
			Files.writeString(file(), GSON.toJson(saved));
		} catch (Exception e) {
			OverDriveClient.LOG.warn("Couldn't save overdrive-theme.json", e);
		}
	}

	/** Copies the picked theme (and accent) into the colours everything draws with. */
	public static void apply() {
		Preset p = PRESETS[Math.max(0, Math.min(saved.theme, PRESETS.length - 1))];
		int accent = p.accent(), accent2 = p.accent2();
		if (saved.accent >= 0 && saved.accent < ACCENTS.length) {
			accent = ACCENTS[saved.accent];
			accent2 = mix(accent, p.light() ? 0xFFFFFFFF : 0xFF000000, 0.28f);
		}
		PINK = accent;
		PURPLE = accent2;
		TEXT = p.text();
		MUTED = p.muted();
		BOX = p.box();
		BOX_ON = alpha(accent2, 0xCC);
		PANEL = p.panel();
		PANEL2 = p.panel2();
		PANEL3 = p.panel3();
		LIGHT = p.light();
	}

	public static boolean animations() {
		return saved.animations;
	}

	// ----- colour helpers -----

	public static int alpha(int color, int a) {
		return (a << 24) | (color & 0xFFFFFF);
	}

	public static int mix(int a, int b, float t) {
		int aa = a >>> 24, ar = (a >> 16) & 255, ag = (a >> 8) & 255, ab = a & 255;
		int ba = b >>> 24, br = (b >> 16) & 255, bg = (b >> 8) & 255, bb = b & 255;
		return ((int) (aa + (ba - aa) * t) << 24) | ((int) (ar + (br - ar) * t) << 16) | ((int) (ag + (bg - ag) * t) << 8) | (int) (ab + (bb - ab) * t);
	}

	/** Moves `current` toward `target` smoothly (or jumps there with animations off). */
	public static float approach(float current, float target) {
		if (!saved.animations) return target;
		float next = current + (target - current) * 0.35f;
		return Math.abs(target - next) < 0.01f ? target : next;
	}

	// ----- drawing -----

	/** Rectangle with 1px cut corners, so it looks rounded at Minecraft scale. */
	public static void box(GuiGraphics g, int x, int y, int w, int h, int color) {
		g.fill(x + 1, y, x + w - 1, y + h, color);
		g.fill(x, y + 1, x + 1, y + h - 1, color);
		g.fill(x + w - 1, y + 1, x + w, y + h - 1, color);
	}

	public static void outline(GuiGraphics g, int x, int y, int w, int h, int color) {
		g.fill(x + 1, y, x + w - 1, y + 1, color);
		g.fill(x + 1, y + h - 1, x + w - 1, y + h, color);
		g.fill(x, y + 1, x + 1, y + h - 1, color);
		g.fill(x + w - 1, y + 1, x + w, y + h - 1, color);
	}

	/** Accent fade, left to right, with cut corners. */
	public static void accentBox(GuiGraphics g, int x, int y, int w, int h) {
		g.fillGradient(x + 1, y, x + w - 1, y + h, PINK, PURPLE);
		g.fill(x, y + 1, x + 1, y + h - 1, PINK);
		g.fill(x + w - 1, y + 1, x + w, y + h - 1, PURPLE);
	}
}
