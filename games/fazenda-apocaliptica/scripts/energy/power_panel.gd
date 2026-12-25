class_name PowerPanel
extends PowerDevice
## Wall panel wired into the network: interacting opens the power report for its network. Draws no power.

func grid_kind() -> PowerGrid.Kind:
	return PowerGrid.Kind.CONSUMER


func grid_active() -> bool:
	return false  # a monitor: never counted as demand
