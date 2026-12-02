package com.overdrive.client;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;

/** Drag HUD parts around with the mouse. */
public class EditHudScreen extends Screen {
	private final Screen parent;
	private HudModule dragging;
	private int grabX, grabY;
	private boolean wasDown;

	public EditHudScreen(Screen parent) {
		super(Component.literal("Edit HUD layout"));
		this.parent = parent;
	}

	@Override
	protected void init() {
		addRenderableWidget(new ODButton(this.width / 2 - 45, this.height - 30, 90, 22, "Done", null, null, true, b -> this.onClose()));
	}

	@Override
	public void renderBackground(GuiGraphics g, int mouseX, int mouseY, float delta) {
		g.fill(0, 0, this.width, this.height, 0x55000000);
		// faint grid to line things up
		for (int x = 0; x < this.width; x += 20) g.fill(x, 0, x + 1, this.height, 0x14FFFFFF);
		for (int y = 0; y < this.height; y += 20) g.fill(0, y, this.width, y + 1, 0x14FFFFFF);
	}

	@Override
	public void render(GuiGraphics g, int mouseX, int mouseY, float delta) {
		Modules.trackClicks(this.minecraft);
		boolean down = this.minecraft.mouseHandler.isLeftPressed();
		boolean overButton = mouseY >= this.height - 32;

		// pick up a part
		if (down && !wasDown && !overButton) {
			for (int i = Modules.ALL.size() - 1; i >= 0; i--) {
				HudModule m = Modules.ALL.get(i);
				if (!m.isHud() || !m.enabled()) continue;
				int x = m.x(g, this.minecraft), y = m.y(g, this.minecraft);
				if (mouseX >= x && mouseX < x + m.width(this.minecraft) && mouseY >= y && mouseY < y + m.height(this.minecraft)) {
					dragging = m;
					grabX = mouseX - x;
					grabY = mouseY - y;
					break;
				}
			}
		}
		// move it
		if (down && dragging != null) {
			Config.ModuleState s = Config.get(dragging);
			int nx = mouseX - grabX, ny = mouseY - grabY;
			// snap to the screen edges
			if (Math.abs(nx) < 4) nx = 2;
			if (Math.abs(ny) < 4) ny = 2;
			int w = dragging.width(this.minecraft), h = dragging.height(this.minecraft);
			if (Math.abs(this.width - (nx + w)) < 4) nx = this.width - w - 2;
			if (Math.abs(this.height - (ny + h)) < 4) ny = this.height - h - 2;
			s.x = Math.max(0, Math.min(nx, this.width - w));
			s.y = Math.max(0, Math.min(ny, this.height - h));
		}
		if (!down && dragging != null) {
			dragging = null;
			Config.save();
		}
		wasDown = down;

		// draw every part that's on, with an outline
		for (HudModule m : Modules.ALL) {
			if (!m.isHud() || !m.enabled()) continue;
			int x = m.x(g, this.minecraft), y = m.y(g, this.minecraft);
			int w = m.width(this.minecraft), h = m.height(this.minecraft);
			boolean hot = m == dragging || (dragging == null && mouseX >= x && mouseX < x + w && mouseY >= y && mouseY < y + h);
			m.draw(g, this.minecraft, x, y, true);
			Theme.outline(g, x - 2, y - 2, w + 4, h + 4, hot ? Theme.PINK : Theme.alpha(Theme.PURPLE, 0x88));
		}

		String tip = "Drag parts to move them  |  turn parts on/off in the OverDrive menu";
		g.drawCenteredString(this.font, tip, this.width / 2, this.height - 44, Theme.TEXT);
		super.render(g, mouseX, mouseY, delta);
	}

	@Override
	public boolean isPauseScreen() {
		return false;
	}

	@Override
	public void onClose() {
		Config.save();
		this.minecraft.setScreen(parent);
	}
}
