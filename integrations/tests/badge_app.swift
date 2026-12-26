// An app that sets a Dock badge like a mail program does. Each argument is a label that stays for two seconds, "-" is none.
import AppKit
let app = NSApplication.shared
app.setActivationPolicy(.regular)
var labels = Array(CommandLine.arguments.dropFirst())
func next() {
    guard !labels.isEmpty else { app.terminate(nil); return }
    let label = labels.removeFirst()
    app.dockTile.badgeLabel = label == "-" ? nil : label
    DispatchQueue.main.asyncAfter(deadline: .now() + 2) { next() }
}
DispatchQueue.main.async { next() }
app.run()
