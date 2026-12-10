## Reads the processor, graphics card, video memory, system memory and operating system
## (PLAN.md Part 0 item 12: PP2-04 records the owner's PC by a program).
class_name SysInfo
extends RefCounted


static func lines() -> PackedStringArray:
	var out := PackedStringArray()
	out.append("Processor: %s; %d logical processors" % [OS.get_processor_name(), OS.get_processor_count()])
	out.append("Graphics card: %s; vendor: %s" % [RenderingServer.get_video_adapter_name(),
		RenderingServer.get_video_adapter_vendor()])
	var di := OS.get_video_adapter_driver_info()
	out.append("Graphics driver: %s" % [" ".join(di) if not di.is_empty() else "not read"])
	out.append("Graphics interface: %s; rendering method: %s; rendering driver: %s" % [
		RenderingServer.get_video_adapter_api_version(),
		RenderingServer.get_current_rendering_method(),
		RenderingServer.get_current_rendering_driver_name()])
	var mem := OS.get_memory_info()
	out.append("System memory: %.2f GiB physical; %.2f GiB available at the end of the run" % [
		mem.get("physical", -1) / 1073741824.0, mem.get("available", -1) / 1073741824.0])
	out.append("Operating system: %s %s %s" % [OS.get_name(), OS.get_distribution_name(), OS.get_version()])
	out.append("Screen: %s pixels, %.0f Hz" % [DisplayServer.screen_get_size(),
		DisplayServer.screen_get_refresh_rate()])
	out.append("Godot: %s" % Engine.get_version_info().get("string", "?"))
	if OS.get_name() == "Windows":
		out.append_array(_windows())
	else:
		out.append("Video memory: not read on this operating system")
	return out


## Windows: video memory is read from the system, because Godot does not report it.
## Win32_VideoController.AdapterRAM is a 32-bit number and shows at most 4 GiB; the registry
## value HardwareInformation.qwMemorySize holds the full size where the driver writes it.
static func _windows() -> PackedStringArray:
	var ps := "Get-CimInstance Win32_Processor | ForEach-Object { 'Windows processor: ' + $_.Name + '; cores: ' + $_.NumberOfCores + '; logical: ' + $_.NumberOfLogicalProcessors }; " \
		+ "Get-CimInstance Win32_ComputerSystem | ForEach-Object { 'Windows memory bytes: ' + $_.TotalPhysicalMemory }; " \
		+ "Get-CimInstance Win32_OperatingSystem | ForEach-Object { 'Windows version: ' + $_.Caption + ' ' + $_.Version }; " \
		+ "Get-CimInstance Win32_VideoController | ForEach-Object { 'Windows graphics card: ' + $_.Name + '; AdapterRAM bytes (at most 4 GiB): ' + $_.AdapterRAM + '; driver: ' + $_.DriverVersion + '; mode: ' + $_.VideoModeDescription }; " \
		+ "Get-ItemProperty -Path 'HKLM:\\SYSTEM\\ControlSet001\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}\\0*' -ErrorAction SilentlyContinue | ForEach-Object { if ($_.'HardwareInformation.qwMemorySize') { 'Video memory bytes (registry): ' + $_.'HardwareInformation.qwMemorySize' + '; ' + $_.DriverDesc } }"
	var res := []
	var code := OS.execute("powershell.exe", ["-NoProfile", "-NonInteractive", "-Command", ps], res, true)
	var out := PackedStringArray()
	if code != 0 or res.is_empty():
		out.append("Windows details: PowerShell did not answer (exit code %d)" % code)
		return out
	for line in String(res[0]).split("\n"):
		var l := line.strip_edges()
		if l != "":
			out.append(l)
	return out
