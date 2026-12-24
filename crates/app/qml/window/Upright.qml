import QtQuick

// For an item that is a layer while it fades. Without a GPU Qt mirrors a layer to turn it the right
// way up, and cuts off its top on screens with a scale such as 125 %. So the layer has to stay as it
// is (NoMirroring), which leaves it upside down, and this turns the item around instead.
Scale {
    required property Item item

    origin.y: item.height / 2
    yScale: item.layer.enabled ? -1 : 1
}
