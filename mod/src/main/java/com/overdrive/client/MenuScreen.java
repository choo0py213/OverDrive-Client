package com.overdrive.client;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;

import java.util.ArrayList;
import java.util.List;

/** The OverDrive menu (Right Shift): tabs, pages of tiles to turn things on/off, and the layout editor. */
public class MenuScreen extends Screen {
	private static final String[] TABS = {"All", HudModule.HUD, HudModule.PLAYER, HudModule.WORLD, HudModule.FEATURES};
	private static final int COLS = 4;
	private static final int ROWS = 3;
	private static final int TILE_W = 100;
	private static final int TILE_H = 46;
	private static final int GAP = 6;

	// remembered while the game is open
	private static String tab = "All";
	private static int page = 0;

	private int px, py, pw, ph, pages, shown;

	public MenuScreen() {
		super(Component.literal("OverDrive"));
	}

	private List<HudModule> inTab() {
		List<HudModule> out = new ArrayList<>();
		for (HudModule m : Modules.ALL) {
			if (tab.equals("All") || m.category.equals(tab)) out.add(m);
		}
		return out;
	}

	@Override
	protected void init() {
		List<HudModule> list = inTab();
		shown = list.size();
		int per = COLS * ROWS;
		pages = Math.max(1, (list.size() + per - 1) / per);
		page = Math.max(0, Math.min(page, pages - 1));

		pw = COLS * TILE_W + (COLS - 1) * GAP + 28;
		ph = 58 + ROWS * TILE_H + (ROWS - 1) * GAP + 12 + 22 + 12;
		px = (this.width - pw) / 2;
		py = Math.max(2, (this.height - ph) / 2);

		// tabs
		int tx = px + 14;
		for (String t : TABS) {
			int w = this.font.width(t) + 16;
			final String name = t;
			addRenderableWidget(new ODButton(tx, py + 30, w, 18, t, null, null, t.equals(tab), b -> {
				tab = name;
				page = 0;
				this.rebuildWidgets();
			}));
			tx += w + 4;
		}

		// tiles for this page
		for (int i = 0; i < per; i++) {
			int idx = page * per + i;
			if (idx >= list.size()) break;
			HudModule m = list.get(idx);
			int x = px + 14 + (i % COLS) * (TILE_W + GAP);
			int y = py + 58 + (i / COLS) * (TILE_H + GAP);
			addRenderableWidget(new ODButton(x, y, TILE_W, TILE_H, m.name, m.description, m::enabled, false, b -> {
				Config.ModuleState s = Config.get(m);
				s.enabled = !s.enabled;
				Config.save();
			}));
		}

		// bottom row
		int by = py + ph - 12 - 22;
		addRenderableWidget(new ODButton(px + 14, by, 104, 22, "Edit HUD layout", null, null, true,
				b -> this.minecraft.setScreen(new EditHudScreen(this))));
		addRenderableWidget(new ODButton(px + 14 + 110, by, 64, 22, "Reset all", null, null, false, b -> {
			for (HudModule m : Modules.ALL) Config.reset(m);
			Config.save();
		}));
		int doneX = px + pw - 14 - 60;
		addRenderableWidget(new ODButton(doneX, by, 60, 22, "Done", null, null, false, b -> this.onClose()));
		if (pages > 1) {
			int nx = doneX - 10 - 22;
			int bx = nx - 62 - 22;
			addRenderableWidget(new ODButton(bx, by, 22, 22, "<", null, null, false, b -> {
				page = (page + pages - 1) % pages;
				this.rebuildWidgets();
			}));
			addRenderableWidget(new ODButton(nx, by, 22, 22, ">", null, null, false, b -> {
				page = (page + 1) % pages;
				this.rebuildWidgets();
			}));
		}
	}

	@Override
	public void renderBackground(GuiGraphics g, int mouseX, int mouseY, float delta) {
		g.fillGradient(0, 0, this.width, this.height, 0xA00A0612, 0xC0140A22);
	}

	@Override
	public void render(GuiGraphics g, int mouseX, int mouseY, float delta) {
		// panel
		Theme.box(g, px, py, pw, ph, Theme.PANEL);
		g.fillGradient(px + 1, py, px + pw - 1, py + 3, Theme.PINK, Theme.PURPLE);
		Theme.outline(g, px, py, pw, ph, 0x66B35CF2);

		// title
		g.drawString(this.font, "OVERDRIVE", px + 14, py + 12, Theme.PINK, true);
		int tw = this.font.width("OVERDRIVE ");
		g.drawString(this.font, "CLIENT", px + 14 + tw, py + 12, Theme.TEXT, true);
		int on = 0;
		for (HudModule m : Modules.ALL) if (m.enabled()) on++;
		String count = on + " of " + Modules.ALL.size() + " on";
		g.drawString(this.font, count, px + 14 + tw + this.font.width("CLIENT") + 10, py + 12, Theme.MUTED, false);
		String hint = "Esc to close";
		g.drawString(this.font, hint, px + pw - 14 - this.font.width(hint), py + 12, Theme.MUTED, false);

		if (shown == 0) {
			g.drawCenteredString(this.font, "Nothing here yet", px + pw / 2, py + 100, Theme.MUTED);
		}
		if (pages > 1) {
			int doneX = px + pw - 14 - 60;
			int nx = doneX - 10 - 22;
			String label = (page + 1) + " / " + pages;
			g.drawCenteredString(this.font, label, nx - 31, py + ph - 12 - 22 + 7, Theme.TEXT);
		}

		super.render(g, mouseX, mouseY, delta);
	}

	@Override
	public boolean isPauseScreen() {
		return false;
	}

	@Override
	public void onClose() {
		Config.save();
		super.onClose();
	}
}
