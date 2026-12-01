package com.overdrive.client;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;

/** One thing in the OverDrive menu: a HUD part (FPS, keystrokes...) or a feature (zoom, fullbright...). */
public abstract class HudModule {
	public static final String HUD = "HUD";
	public static final String PLAYER = "Player";
	public static final String WORLD = "World";
	public static final String FEATURES = "Features";

	public final String id;
	public final String name;
	public final String description;
	public final String category;
	public final boolean defaultOn;
	public final int defaultX;
	public final int defaultY;

	protected HudModule(String id, String name, String description, String category, boolean defaultOn, int defaultX, int defaultY) {
		this.id = id;
		this.name = name;
		this.description = description;
		this.category = category;
		this.defaultOn = defaultOn;
		this.defaultX = defaultX;
		this.defaultY = defaultY;
	}

	/** false for features that don't draw anything (zoom, toggle sprint...). */
	public boolean isHud() {
		return true;
	}

	public abstract int width(Minecraft mc);

	public abstract int height(Minecraft mc);

	/** preview = drawn in the layout editor (show example values when there's nothing to show). */
	public abstract void draw(GuiGraphics g, Minecraft mc, int x, int y, boolean preview);

	/** Runs every game tick (20 times a second), on or off. */
	public void tick(Minecraft mc, boolean enabled) {}

	public boolean enabled() {
		return Config.get(this).enabled;
	}

	/** Position kept inside the screen. A negative x counts from the right edge. */
	public int x(GuiGraphics g, Minecraft mc) {
		int raw = Config.get(this).x;
		if (raw < 0) raw = g.guiWidth() + raw - width(mc);
		return Math.max(0, Math.min(raw, g.guiWidth() - width(mc)));
	}

	public int y(GuiGraphics g, Minecraft mc) {
		return Math.max(0, Math.min(Config.get(this).y, g.guiHeight() - height(mc)));
	}

	/** A feature with nothing on the HUD. */
	public abstract static class Feature extends HudModule {
		protected Feature(String id, String name, String description, boolean defaultOn) {
			super(id, name, description, FEATURES, defaultOn, 0, 0);
		}

		@Override
		public boolean isHud() {
			return false;
		}

		@Override
		public int width(Minecraft mc) {
			return 0;
		}

		@Override
		public int height(Minecraft mc) {
			return 0;
		}

		@Override
		public void draw(GuiGraphics g, Minecraft mc, int x, int y, boolean preview) {}
	}
}
