package com.overdrive.client;

import com.mojang.blaze3d.platform.InputConstants;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keybinding.v1.KeyBindingHelper;
import net.fabricmc.fabric.api.client.rendering.v1.hud.HudElementRegistry;
import net.fabricmc.fabric.api.client.rendering.v1.hud.VanillaHudElements;
import net.fabricmc.fabric.api.event.player.AttackEntityCallback;
import net.minecraft.client.DeltaTracker;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.resources.Identifier;
import net.minecraft.world.InteractionResult;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/** OverDrive Client in-game: Right Shift opens the OverDrive menu, and the HUD is drawn every frame. */
public class OverDriveClient implements ClientModInitializer {
	public static final String MOD_ID = "overdrive";
	public static final Logger LOG = LoggerFactory.getLogger("OverDrive");

	public static KeyMapping openMenu;
	public static KeyMapping zoomKey;

	@Override
	public void onInitializeClient() {
		Config.load();
		Theme.load();

		KeyMapping.Category category = KeyMapping.Category.register(Identifier.fromNamespaceAndPath(MOD_ID, "overdrive"));
		openMenu = KeyBindingHelper.registerKeyBinding(new KeyMapping(
				"key.overdrive.menu",
				InputConstants.Type.KEYSYM,
				InputConstants.KEY_RSHIFT,
				category
		));
		zoomKey = KeyBindingHelper.registerKeyBinding(new KeyMapping(
				"key.overdrive.zoom",
				InputConstants.Type.KEYSYM,
				InputConstants.KEY_C,
				category
		));

		ClientTickEvents.END_CLIENT_TICK.register(mc -> {
			Modules.tick(mc);
			while (openMenu.consumeClick()) {
				if (mc.screen == null) {
					mc.setScreen(new MenuScreen());
				}
			}
		});

		// reach + combo
		AttackEntityCallback.EVENT.register((player, world, hand, entity, hit) -> {
			if (world.isClientSide()) Modules.onAttack(Minecraft.getInstance(), player, entity);
			return InteractionResult.PASS;
		});

		HudElementRegistry.attachElementBefore(
				VanillaHudElements.CHAT,
				Identifier.fromNamespaceAndPath(MOD_ID, "hud"),
				OverDriveClient::renderHud
		);

		// custom crosshair (falls back to the normal one when it's off)
		HudElementRegistry.replaceElement(VanillaHudElements.CROSSHAIR, vanilla -> (g, delta) -> {
			Minecraft mc = Minecraft.getInstance();
			if (Modules.CROSSHAIR.enabled() && mc.options.getCameraType().isFirstPerson()) {
				int cx = g.guiWidth() / 2, cy = g.guiHeight() / 2;
				g.fill(cx - 6, cy, cx - 2, cy + 1, Theme.PINK);
				g.fill(cx + 3, cy, cx + 7, cy + 1, Theme.PINK);
				g.fill(cx, cy - 6, cx + 1, cy - 2, Theme.PINK);
				g.fill(cx, cy + 3, cx + 1, cy + 7, Theme.PINK);
				g.fill(cx, cy, cx + 1, cy + 1, 0xFFFFFFFF);
			} else {
				vanilla.render(g, delta);
			}
		});

		LOG.info("OverDrive Client loaded - press Right Shift in-game");
	}

	private static void renderHud(GuiGraphics g, DeltaTracker delta) {
		Minecraft mc = Minecraft.getInstance();
		Modules.trackClicks(mc);
		if (mc.player == null || mc.options.hideGui || mc.screen instanceof EditHudScreen) return;
		for (HudModule m : Modules.ALL) {
			if (m.isHud() && m.enabled()) {
				m.draw(g, mc, m.x(g, mc), m.y(g, mc), false);
			}
		}
	}
}
