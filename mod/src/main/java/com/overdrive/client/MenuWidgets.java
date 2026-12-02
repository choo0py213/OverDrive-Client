package com.overdrive.client;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.Button;
import net.minecraft.network.chat.Component;

/** The pieces of the OverDrive menu. */
public final class MenuWidgets {
	private MenuWidgets() {}

	static String fit(Font f, String s, int w) {
		if (f.width(s) <= w) return s;
		while (s.length() > 1 && f.width(s + "...") > w) s = s.substring(0, s.length() - 1);
		return s + "...";
	}

	/** A small rounded on/off switch. `t` goes 0 (off) to 1 (on) so it can slide. */
	static void toggle(GuiGraphics g, int x, int y, float t, boolean hover) {
		int w = 18, h = 10;
		Theme.box(g, x, y, w, h, hover ? Theme.PANEL3 : Theme.mix(Theme.PANEL3, Theme.PANEL2, 0.4f));
		if (t > 0.02f) {
			g.fill(x + 1, y, x + 1 + Math.round((w - 2) * t), y + h, Theme.alpha(Theme.PINK, (int) (255 * t)));
		}
		int knob = x + 1 + Math.round((w - 10) * t);
		Theme.box(g, knob, y + 1, 8, 8, t > 0.5f ? 0xFFFFFFFF : Theme.MUTED);
	}

	/** Draws one widget. */
	interface Painter {
		void paint(GuiGraphics g, Font f, int x, int y, int w, int h, boolean hover, float hoverT);
	}

	/** A clickable thing that draws itself with a Painter and fades on hover. */
	public static class Click extends Button {
		private final Painter painter;
		private final String tip;
		private float hoverT;

		Click(int x, int y, int w, int h, String label, String tip, Painter painter, OnPress press) {
			super(x, y, w, h, Component.literal(label), press, DEFAULT_NARRATION);
			this.painter = painter;
			this.tip = tip;
		}

		String tip() {
			return isHovered() && visible ? tip : null;
		}

		@Override
		protected void renderContents(GuiGraphics g, int mouseX, int mouseY, float delta) {
			hoverT = Theme.approach(hoverT, isHovered() ? 1f : 0f);
			painter.paint(g, Minecraft.getInstance().font, getX(), getY(), getWidth(), getHeight(), isHovered(), hoverT);
		}
	}

	/**
	 * A module card that looks like the launcher's mod cards:
	 * a tinted banner with the icon, the name, its category and an On / Off pill.
	 */
	public static class Tile extends Button {
		HudModule module;
		private float hoverT, onT = -1f;

		Tile(int x, int y, int w, int h) {
			super(x, y, w, h, Component.empty(), b -> {
				HudModule m = ((Tile) b).module;
				if (m == null) return;
				Config.ModuleState s = Config.get(m);
				s.enabled = !s.enabled;
				Config.save();
			}, DEFAULT_NARRATION);
		}

		void set(HudModule m) {
			if (m != module) onT = -1f;
			this.module = m;
			this.visible = m != null;
			this.active = m != null;
			setMessage(m == null ? Component.empty() : Component.literal(m.name));
		}

		String tip() {
			return isHovered() && module != null ? module.description : null;
		}

		@Override
		protected void renderContents(GuiGraphics g, int mouseX, int mouseY, float delta) {
			if (module == null) return;
			Font f = Minecraft.getInstance().font;
			int x = getX(), y = getY(), w = getWidth(), h = getHeight();
			boolean on = module.enabled();
			hoverT = Theme.approach(hoverT, isHovered() ? 1f : 0f);
			onT = onT < 0 ? (on ? 1f : 0f) : Theme.approach(onT, on ? 1f : 0f);

			// card
			g.fill(x + 1, y + 2, x + w + 1, y + h + 2, 0x30000000); // soft shadow
			Theme.box(g, x, y, w, h, Theme.mix(Theme.PANEL2, Theme.PANEL3, hoverT));

			// banner, tinted with the accent when it's on
			int bh = 22;
			int grey = Theme.mix(Theme.PANEL3, Theme.MUTED, 0.25f);
			int top = Theme.mix(Theme.mix(grey, Theme.PANEL2, 0.4f), Theme.mix(Theme.PINK, Theme.PANEL2, 0.45f), onT);
			int bottom = Theme.mix(Theme.mix(grey, Theme.PANEL2, 0.7f), Theme.mix(Theme.PURPLE, Theme.PANEL2, 0.7f), onT);
			g.fillGradient(x + 1, y, x + w - 1, y + bh, top, bottom);
			g.fill(x, y + 1, x + 1, y + bh, top);
			g.fill(x + w - 1, y + 1, x + w, y + bh, top);
			g.fill(x + 1, y + bh, x + w - 1, y + bh + 1, 0x30000000);

			// icon in a rounded square, in the middle of the banner
			int ix = x + (w - 20) / 2, iy = y + 2 - Math.round(hoverT);
			Theme.box(g, ix, iy, 20, 20, Theme.mix(Theme.PANEL3, Theme.PANEL, 0.2f));
			int iconColor = Theme.mix(Theme.MUTED, Theme.TEXT, Math.max(onT, hoverT * 0.6f));
			Icons.draw(g, Icons.forModule(module.id), ix + 2, iy + 2, 2, iconColor, Theme.mix(Theme.MUTED, Theme.PINK, onT));

			// name + category
			g.drawString(f, fit(f, module.name, w - 8), x + 4, y + bh + 4, Theme.TEXT, true);

			// bottom row: category and the On / Off pill (like Install / Installed)
			int py = y + h - 12;
			String cat = module.category;
			g.drawString(f, fit(f, cat, w - 34), x + 4, py + 2, Theme.MUTED, false);
			int pw = 26, px = x + w - pw - 3;
			if (onT > 0.5f) {
				Theme.accentBox(g, px, py, pw, 10);
				g.drawCenteredString(f, "On", px + pw / 2, py + 1, 0xFFFFFFFF);
			} else {
				Theme.box(g, px, py, pw, 10, Theme.mix(Theme.PANEL3, Theme.PINK, 0.15f * hoverT + 0.05f));
				g.drawCenteredString(f, "Off", px + pw / 2, py + 1, Theme.MUTED);
			}
			if (hoverT > 0.05f) Theme.outline(g, x, y, w, h, Theme.alpha(Theme.PINK, (int) (0x88 * hoverT)));
		}
	}
}
