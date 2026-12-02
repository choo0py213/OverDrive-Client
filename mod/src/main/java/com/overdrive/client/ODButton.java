package com.overdrive.client;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Font;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.Button;
import net.minecraft.network.chat.Component;

import java.util.function.BooleanSupplier;

/** A purple OverDrive button. With a toggle it's a module tile showing ON / OFF. */
public class ODButton extends Button {
	private final String subtitle;
	private final BooleanSupplier toggle;
	private final boolean primary;

	public ODButton(int x, int y, int w, int h, String label, String subtitle, BooleanSupplier toggle, boolean primary, OnPress onPress) {
		super(x, y, w, h, Component.literal(label), onPress, DEFAULT_NARRATION);
		this.subtitle = subtitle;
		this.toggle = toggle;
		this.primary = primary;
	}

	@Override
	protected void renderContents(GuiGraphics g, int mouseX, int mouseY, float delta) {
		Font f = Minecraft.getInstance().font;
		int x = getX(), y = getY(), w = getWidth(), h = getHeight();
		boolean hover = isHoveredOrFocused();

		if (toggle == null) {
			// normal button
			if (primary) {
				Theme.accentBox(g, x, y, w, h);
				if (hover) Theme.box(g, x, y, w, h, 0x30FFFFFF);
			} else {
				Theme.box(g, x, y, w, h, hover ? Theme.PANEL3 : Theme.PANEL2);
			}
			g.drawCenteredString(f, getMessage().getString(), x + w / 2, y + (h - 8) / 2, Theme.TEXT);
			return;
		}

		// module tile
		boolean on = toggle.getAsBoolean();
		Theme.box(g, x, y, w, h, hover ? Theme.PANEL3 : Theme.PANEL2);
		if (on) Theme.outline(g, x, y, w, h, Theme.alpha(Theme.PINK, 0xAA));
		g.drawString(f, getMessage().getString(), x + 7, y + 7, Theme.TEXT, true);
		if (subtitle != null && !subtitle.isEmpty()) {
			String s = subtitle;
			while (f.width(s) > w - 14 && s.length() > 4) s = s.substring(0, s.length() - 4) + "...";
			g.drawString(f, s, x + 7, y + 18, Theme.MUTED, false);
		}
		int pw = 26, ph = 11;
		int px = x + 7, py = y + h - ph - 6;
		if (on) {
			Theme.accentBox(g, px, py, pw, ph);
		} else {
			Theme.box(g, px, py, pw, ph, Theme.PANEL3);
		}
		g.drawCenteredString(f, on ? "ON" : "OFF", px + pw / 2, py + 2, on ? 0xFFFFFFFF : Theme.MUTED);
	}
}
