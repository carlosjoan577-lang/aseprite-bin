package net.minecraftforge.fml.common.eventhandler;
public class EventBus { public void register(Object o) { baker.Bake.subscribers.add(o); } public boolean post(Event e) { return false; } }
