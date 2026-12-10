## The text on screen: state of the view, tool, workers and timer, the ghost label, messages,
## and the one-page instruction for the owner (key H).
class_name Hud
extends CanvasLayer

const HELP := """[b]UNDERMINE TIME — digging prototype PP2-06[/b]          H shows or hides this page

[b]Task.[/b] Dig a tunnel under the enemy wall and collapse the [b]west tower[/b] (the left tower with the red band). A clock starts with your first order and stops when a tower collapses; the time is written to the file PP2-06-result.txt next to the program.

[b]Undermining (GDD §6.5).[/b] A tower's [b]support zone[/b] is its 2 × 2 cells and a ring 1 cell wide around them: 4 × 4 = 16 columns. The [b]roof[/b] is the top H levels of ground under the tower, H being its height: the towers here are 5 levels high and stand on level 0, so the roof is levels 0 to −4. A column [b]supports[/b] the tower while every cube below the roof, from −5 down to −7, is solid; one open cube there breaks it. The tower stands while one column supports it. When the last one breaks, the ground drops into the open cubes and the tower sinks. [b]Click a structure[/b] to see its zone: green = column still supporting, red cross = broken.

[b]Views (GDD §18.5).[/b] [b]0[/b] surface view. [b]1[/b] to [b]7[/b]: cut at level −1 to −7 (hold [b]U[/b] for +1 to +7). Hold two or more number keys for 1 s to see those levels together, for example 4 and 5. [b]V[/b] changes the style: cut with faded depth, cut level only, all levels. Camera: [b]W A S D[/b] or arrow keys move, [b]Q E[/b] turn, mouse wheel zooms, [b]Home[/b] resets. Black cells: geology not known yet; it becomes known when you dig next to it.

[b]Drawing tools (GDD §18.9).[/b]
• [b]T tunnel[/b]: click the start on the ground in the surface view, then click points along the route. The level of the view sets the level of the next point: press [b]5[/b], then click, and that point lies at −5. Between points the tunnel slopes evenly, at most 1 level per cell. [b][ ][/b] set the width, [b]Shift+[ ][/b] the height. [b]Enter[/b] gives the order.
• [b]X excavation volume[/b] (in a level view): drag a rectangle on the cut level, then move the mouse down or turn the wheel to set the depth downward from the cut; click or [b]Enter[/b] gives the order.
• [b]P pile site[/b]: click the cell where the dug soil goes. Without it the workers choose a cell near the tunnel mouth.
• [b]M[/b] turns mining on or off for the tool: stone, ore and crystal are red unless mining is on, and mining a cube takes 4 to 6 times as long as digging soil.
• The ghost shows the cubes (green: dug; red: cannot be used; dark: geology unknown, not counted), the timber for shoring (1 per cube with ground above it), and the pile it makes.
• [b]Shift+Enter[/b] adds the order after the current ones; [b]Enter[/b] alone replaces them. [b]Escape[/b] cancels the tool, [b]Backspace[/b] removes the last point.

[b]Hint.[/b] One way: a tunnel from south of the tower down to −5, then a volume 4 × 4 × 1 at −5 under the tower's zone. [b]Ctrl+R[/b] starts again."""

var status: Label
var ghost_label: Label
var message: Label
var help: PanelContainer
var big: Label
var _msg_time := 0.0


func _ready() -> void:
	var panel := PanelContainer.new()
	panel.position = Vector2(10, 10)
	panel.add_theme_stylebox_override("panel", _box(Color(0, 0, 0, 0.62)))
	add_child(panel)
	status = Label.new()
	status.add_theme_font_size_override("font_size", 17)
	panel.add_child(status)
	ghost_label = Label.new()
	ghost_label.add_theme_font_size_override("font_size", 16)
	ghost_label.add_theme_color_override("font_outline_color", Color(0, 0, 0))
	ghost_label.add_theme_constant_override("outline_size", 6)
	add_child(ghost_label)
	message = Label.new()
	message.add_theme_font_size_override("font_size", 20)
	message.add_theme_color_override("font_outline_color", Color(0, 0, 0))
	message.add_theme_constant_override("outline_size", 6)
	message.anchor_top = 1.0
	message.anchor_bottom = 1.0
	message.position = Vector2(14, -40)
	add_child(message)
	big = Label.new()
	big.add_theme_font_size_override("font_size", 30)
	big.add_theme_color_override("font_color", Color(1.0, 0.86, 0.3))
	big.add_theme_color_override("font_outline_color", Color(0, 0, 0))
	big.add_theme_constant_override("outline_size", 8)
	big.anchor_left = 0.5
	big.anchor_right = 0.5
	big.position = Vector2(-420, 14)
	big.size = Vector2(840, 40)
	big.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	add_child(big)
	help = PanelContainer.new()
	help.add_theme_stylebox_override("panel", _box(Color(0.04, 0.05, 0.07, 0.94)))
	help.anchor_left = 0.5
	help.anchor_right = 0.5
	help.anchor_top = 0.5
	help.anchor_bottom = 0.5
	help.offset_left = -560
	help.offset_right = 560
	help.offset_top = -420
	help.offset_bottom = 420
	var text := RichTextLabel.new()
	text.bbcode_enabled = true
	text.text = HELP
	text.fit_content = true
	text.add_theme_font_size_override("normal_font_size", 16)
	text.add_theme_font_size_override("bold_font_size", 16)
	help.add_child(text)
	add_child(help)


func _box(c: Color) -> StyleBoxFlat:
	var b := StyleBoxFlat.new()
	b.bg_color = c
	b.content_margin_left = 12
	b.content_margin_right = 12
	b.content_margin_top = 8
	b.content_margin_bottom = 8
	return b


func say(text: String, seconds: float = 4.0) -> void:
	message.text = text
	_msg_time = seconds


func tick(delta: float) -> void:
	if _msg_time > 0.0:
		_msg_time -= delta
		if _msg_time <= 0.0:
			message.text = ""
