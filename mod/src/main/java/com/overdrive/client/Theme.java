package com.overdrive.client;

import net.minecraft.client.gui.GuiGraphics;

/** OverDrive colours (ARGB) and small drawing helpers. */
public final class Theme {
	public static final int PINK = 0xFFF07CD8;
	public static final int PURPLE = 0xFFB35CF2;
	public static final int TEXT = 0xFFF2ECFA;
	public static final int MUTED = 0xFF9C8DB5;
	public static final int BOX = 0x8C140B24;
	public static final int BOX_ON = 0xCCB35CF2;
	public static final int PANEL = 0xF01A1029;
	public static final int PANEL2 = 0xFF2A1C40;
	public static final int PANEL3 = 0xFF3A2858;

	private Theme() {}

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
}
