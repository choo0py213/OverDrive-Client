package com.overdrive.client;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.Button;
import net.minecraft.network.chat.Component;

import java.util.function.IntSupplier;
import java.util.function.Supplier;

/** The pieces of the OverDrive menu. */
public final class MenuWidgets {
	private MenuWidgets() {}

	static String fit(Font f, String s, int w) {
		if (f.width(s) <= w) return s;
		while (s.length() > 1 && f.width(s + "...") > w) s = s.substring(0, s.length() - 1);
		return s + "...";
	}

	/** A small rounded on/off switch. */
	static void toggle(GuiGraphics g, int x, int y, boolean on, boolean hover) {
		int w = 18, h = 10;
		if (on) {
			g.fillGradient(x + 1, y, x + w - 1, y + h, Theme.PINK, Theme.PURPLE);
			g.fill(x, y + 1, x + 1, y + h - 1, Theme.PINK);
			g.fill(x + w - 1, y + 1, x + w, y + h - 1, Theme.PURPLE);
			Theme.box(g, x + w - 9, y + 1, 8, 8, 0xFFFFFFFF);
		} else {
			Theme.box(g, x, y, w, h, hover ? 0xFF5A4580 : 0xFF4A3868);
			Theme.box(g, x + 1, y + 1, 8, 8, Theme.MUTED);
		}
	}

	/** One thing you can turn on/off: icon, name, description and a switch. */
	public static class Tile extends Button {
		HudModule module;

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
			this.module = m;
			this.visible = m != null;
			this.active = m != null;
			setMessage(m == null ? Component.empty() : Component.literal(m.name));
		}

		@Override
		protected void renderContents(GuiGraphics g, int mouseX, int mouseY, float delta) {
			if (module == null) return;
			Font f = Minecraft.getInstance().font;
			int x = getX(), y = getY(), w = getWidth(), h = getHeight();
			boolean on = module.enabled();
			boolean hover = isHoveredOrFocused();

			Theme.box(g, x, y, w, h, hover ? Theme.PANEL3 : Theme.PANEL2);
			if (on) {
				Theme.outline(g, x, y, w, h, 0x99F07CD8);
				g.fill(x, y + 4, x + 2, y + h - 4, Theme.PINK);
			}
			// icon in a little square
			Theme.box(g, x + 6, y + 6, 20, 20, on ? 0x55B35CF2 : 0x33000000);
			Icons.draw(g, Icons.forModule(module.id), x + 8, y + 8, 2, on ? 0xFFFFFFFF : Theme.MUTED, on ? Theme.PINK : 0xFF6E5A8F);

			g.drawString(f, fit(f, module.name, w - 36), x + 31, y + 7, Theme.TEXT, true);
			g.drawString(f, fit(f, module.description, w - 36), x + 31, y + 18, Theme.MUTED, false);

			String cat = module.category.toUpperCase();
			g.drawString(f, cat, x + 7, y + h - 12, on ? Theme.PINK : 0xFF6E5A8F, false);
			toggle(g, x + w - 24, y + h - 14, on, hover);
		}
	}

	/** A category in the sidebar: icon, name and how many are on. */
	public static class Tab extends Button {
		private final String category;
		private final Supplier<String> current;
		private final IntSupplier onCount;

		Tab(int x, int y, int w, int h, String category, Supplier<String> current, IntSupplier onCount, OnPress press) {
			super(x, y, w, h, Component.literal(category), press, DEFAULT_NARRATION);
			this.category = category;
			this.current = current;
			this.onCount = onCount;
		}

		@Override
		protected void renderContents(GuiGraphics g, int mouseX, int mouseY, float delta) {
			Font f = Minecraft.getInstance().font;
			int x = getX(), y = getY(), w = getWidth(), h = getHeight();
			boolean active = category.equals(current.get());
			boolean hover = isHoveredOrFocused();
			if (active) {
				g.fillGradient(x + 1, y, x + w - 1, y + h, 0xFFE070D0, 0xFFA552E8);
				g.fill(x, y + 1, x + 1, y + h - 1, 0xFFE070D0);
				g.fill(x + w - 1, y + 1, x + w, y + h - 1, 0xFFA552E8);
			} else if (hover) {
				Theme.box(g, x, y, w, h, Theme.PANEL3);
			}
			int color = active ? 0xFFFFFFFF : hover ? Theme.TEXT : Theme.MUTED;
			Icons.draw(g, Icons.forCategory(category), x + 6, y + (h - 8) / 2, 1, color, active ? 0xFFFFFFFF : Theme.PINK);
			g.drawString(f, category, x + 19, y + (h - 8) / 2, color, false);
			String n = String.valueOf(onCount.getAsInt());
			g.drawString(f, n, x + w - 6 - f.width(n), y + (h - 8) / 2, active ? 0xFFFFFFFF : 0xFF6E5A8F, false);
		}
	}
}
