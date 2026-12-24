#pragma once
#include <QtCore/QLocale>
#include <QtCore/QStringList>
#include <QtGui/QGuiApplication>
#include <QtGui/QRegion>
#include <QtQuick/QQuickWindow>

#include "rust/cxx.h"

namespace peekoro {

// Call before the application is created.
inline void configureQt()
{
    // The pet's window closes whenever its monitor goes away
    QGuiApplication::setQuitOnLastWindowClosed(false);
    // A few small images need no GPU: without it the pet takes about 20 MB instead of 70
    QQuickWindow::setGraphicsApi(QSGRendererInterface::Software);
}

// The languages the user prefers, the best one first.
inline QStringList systemLanguages()
{
    return QLocale::system().uiLanguages();
}

inline double devicePixelRatio(const QQuickWindow &window)
{
    return window.devicePixelRatio();
}

// Takes the pointer only inside the rectangles and the bubble. The rectangles are given as x, y,
// width, height in sprite pixels, within the pet's stage, which begins at `top` on the right side of
// the window.
inline void setInputShape(QQuickWindow &window, rust::Slice<const std::int32_t> rects, double stageWidth,
                          double top, double pixel, const QRectF &bubble)
{
    QRegion region(bubble.toAlignedRect());
    const double left = window.width() - stageWidth;
    for (std::size_t i = 0; i + 3 < rects.size(); i += 4) {
        const QRectF rect(left + rects[i] * pixel, top + rects[i + 1] * pixel, rects[i + 2] * pixel, rects[i + 3] * pixel);
        region += rect.toAlignedRect();
    }
    // Qt reads an empty mask as "no mask", which would take every click
    window.setMask(region.isEmpty() ? QRegion(-10, -10, 1, 1) : region);
    // The new shape reaches the compositor with the next frame, even if it looks the same
    window.update();
}

inline void requestFrame(QQuickWindow &window)
{
    window.update();
}

} // namespace peekoro
