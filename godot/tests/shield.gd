extends Node
## Keeps a scripted run to its script on a desk where somebody works. The
## window opens under a real pointer and may have the real keyboard: the
## title menu follows the pointer, so a run could begin with Quit. Events
## from the script carry a device number of their own and all others stop
## here. A window closed by hand fails the run.
##
## Add it after the game: the last node in the tree hears input first.

const SCRIPTED := 77

static func send(event: InputEvent) -> void:
	event.device = SCRIPTED
	Input.parse_input_event(event)

func _input(event: InputEvent) -> void:
	if event.device != SCRIPTED:
		get_viewport().set_input_as_handled()

func _notification(what: int) -> void:
	if what == NOTIFICATION_WM_CLOSE_REQUEST:
		push_error("The window was closed before the script ended")
		get_tree().quit(1)
