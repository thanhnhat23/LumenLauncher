package dev.lumen.mixin;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
@Mixin(targets="net.minecraft.client.Minecraft",remap=false)
abstract class FrameMixin {
 @Inject(method="runTick(Z)V",at=@At("HEAD"),require=0,remap=false)
 private void lumen$onFrame(boolean tick, CallbackInfo ci){dev.lumen.FrameMeter.frame();}
}
