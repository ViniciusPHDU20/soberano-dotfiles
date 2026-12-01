pragma Singleton
pragma ComponentBehavior: Bound

import QtQuick
import Quickshell
import Quickshell.Io
import "functions"

Singleton {
    id: root
    property QtObject m3colors
    property QtObject animation
    property QtObject animationCurves
    property QtObject colors
    property QtObject rounding
    property QtObject font
    property QtObject sizes

    m3colors: QtObject {
        property bool darkmode: true
        property color m3primary: "#c7c6c6"
        property color m3onPrimary: "#303031"
        property color m3primaryContainer: "#919190"
        property color m3onPrimaryContainer: "#000000"
        property color m3secondary: "#c8c6c5"
        property color m3onSecondary: "#303030"
        property color m3secondaryContainer: "#474746"
        property color m3onSecondaryContainer: "#e8e5e5"
        property color m3background: "#141313"
        property color m3onBackground: "#e5e2e1"
        property color m3surface: "#141313"
        property color m3surfaceContainerLow: "#1c1c1b"
        property color m3surfaceContainer: "#212020"
        property color m3surfaceContainerHigh: "#2b2b2a"
        property color m3surfaceContainerHighest: "#363535"
        property color m3onSurface: "#e5e2e1"
        property color m3surfaceVariant: "#444748"
        property color m3onSurfaceVariant: "#c4c7c7"
        property color m3inverseSurface: "#e5e2e1"
        property color m3inverseOnSurface: "#313030"
        property color m3outline: "#8e9192"
        property color m3outlineVariant: "#444748"
        property color m3shadow: "#000000"
    }

    colors: QtObject {
        property color colSubtext: m3colors.m3outline
        property color colLayer0: m3colors.m3background
        property color colOnLayer0: m3colors.m3onBackground
        property color colLayer0Border: ColorUtils.mix(root.m3colors.m3outlineVariant, colLayer0, 0.4)
        property color colLayer1: m3colors.m3surfaceContainerLow
        property color colOnLayer1: m3colors.m3onSurfaceVariant
        property color colOnLayer1Inactive: ColorUtils.mix(colOnLayer1, colLayer1, 0.45)
        property color colLayer1Hover: ColorUtils.mix(colLayer1, colOnLayer1, 0.92)
        property color colLayer1Active: ColorUtils.mix(colLayer1, colOnLayer1, 0.85)
        property color colLayer2: m3colors.m3surfaceContainer
        property color colOnLayer2: m3colors.m3onSurface
        property color colLayer2Hover: ColorUtils.mix(colLayer2, colOnLayer2, 0.90)
        property color colLayer2Active: ColorUtils.mix(colLayer2, colOnLayer2, 0.80)
        property color colPrimary: m3colors.m3primary
        property color colOnPrimary: m3colors.m3onPrimary
        property color colSecondary: m3colors.m3secondary
        property color colSecondaryContainer: m3colors.m3secondaryContainer
        property color colOnSecondaryContainer: m3colors.m3onSecondaryContainer
        property color colTooltip: m3colors.m3inverseSurface
        property color colOnTooltip: m3colors.m3inverseOnSurface
        property color colShadow: ColorUtils.transparentize(m3colors.m3shadow, 0.7)
        property color colOutline: m3colors.m3outline
    }

    rounding: QtObject {
        property int unsharpen: 2
        property int verysmall: 8
        property int small: 12
        property int normal: 17
        property int large: 23
        property int full: 9999
        property int screenRounding: large
        property int windowRounding: 18
    }

    font: QtObject {
        property QtObject family: QtObject {
            property string main: "sans-serif"
            property string title: "sans-serif"
            property string expressive: "sans-serif"
        }
        property QtObject pixelSize: QtObject {
            property int smaller: 12
            property int small: 15
            property int normal: 16
            property int larger: 19
            property int huge: 22
        }
    }

    animationCurves: QtObject {
        readonly property list<real> expressiveDefaultSpatial: [0.38, 1.21, 0.22, 1.00, 1, 1]
        readonly property list<real> expressiveEffects: [0.34, 0.80, 0.34, 1.00, 1, 1]
        readonly property list<real> emphasizedDecel: [0.05, 0.7, 0.1, 1, 1, 1]
        readonly property real expressiveDefaultSpatialDuration: 500
        readonly property real expressiveEffectsDuration: 200
    }

    animation: QtObject {
        property QtObject elementMove: QtObject {
            property int duration: animationCurves.expressiveDefaultSpatialDuration
            property int type: Easing.BezierSpline
            property list<real> bezierCurve: animationCurves.expressiveDefaultSpatial
            property Component numberAnimation: Component {
                NumberAnimation {
                    duration: root.animation.elementMove.duration
                    easing.type: root.animation.elementMove.type
                    easing.bezierCurve: root.animation.elementMove.bezierCurve
                }
            }
        }

        property QtObject elementMoveEnter: QtObject {
            property int duration: 400
            property int type: Easing.BezierSpline
            property list<real> bezierCurve: animationCurves.emphasizedDecel
            property Component numberAnimation: Component {
                NumberAnimation {
                    duration: root.animation.elementMoveEnter.duration
                    easing.type: root.animation.elementMoveEnter.type
                    easing.bezierCurve: root.animation.elementMoveEnter.bezierCurve
                }
            }
        }

        property QtObject elementMoveFast: QtObject {
            property int duration: animationCurves.expressiveEffectsDuration
            property int type: Easing.BezierSpline
            property list<real> bezierCurve: animationCurves.expressiveEffects
            property Component numberAnimation: Component {
                NumberAnimation {
                    duration: root.animation.elementMoveFast.duration
                    easing.type: root.animation.elementMoveFast.type
                    easing.bezierCurve: root.animation.elementMoveFast.bezierCurve
                }
            }
        }
    }

    sizes: QtObject {
        property real elevationMargin: 10
    }

    // Paleta viva do Matugen. O Wayle já extrai as cores do wallpaper e mantém
    // este cache; o overview lê o mesmo arquivo em vez de carregar um tema fixo.
    FileView {
        id: matugenFile
        path: Quickshell.env("HOME") + "/.cache/wayle/matugen-colors.json"
        watchChanges: true
        preload: true
        printErrors: false
        onLoaded: root.applyMatugenColors()
        onTextChanged: root.applyMatugenColors()
    }

    function applyMatugenColors() {
        if (!root.m3colors) return;

        const raw = matugenFile.text();
        if (!raw) return;

        let data;
        try {
            data = JSON.parse(raw);
        } catch (e) {
            return;
        }

        const colors = data && data.colors;
        if (!colors) return;

        const pick = (name, fallback) => {
            const entry = colors[name];
            const value = entry && entry.default && entry.default.color;
            return value ? value : fallback;
        };

        root.m3colors.m3primary = pick("primary", root.m3colors.m3primary);
        root.m3colors.m3onPrimary = pick("on_primary", root.m3colors.m3onPrimary);
        root.m3colors.m3primaryContainer = pick("primary_container", root.m3colors.m3primaryContainer);
        root.m3colors.m3onPrimaryContainer = pick("on_primary_container", root.m3colors.m3onPrimaryContainer);
        root.m3colors.m3secondary = pick("secondary", root.m3colors.m3secondary);
        root.m3colors.m3onSecondary = pick("on_secondary", root.m3colors.m3onSecondary);
        root.m3colors.m3secondaryContainer = pick("secondary_container", root.m3colors.m3secondaryContainer);
        root.m3colors.m3onSecondaryContainer = pick("on_secondary_container", root.m3colors.m3onSecondaryContainer);
        root.m3colors.m3background = pick("background", root.m3colors.m3background);
        root.m3colors.m3onBackground = pick("on_background", root.m3colors.m3onBackground);
        root.m3colors.m3surface = pick("surface", root.m3colors.m3surface);
        root.m3colors.m3surfaceContainerLow = pick("surface_container_low", root.m3colors.m3surfaceContainerLow);
        root.m3colors.m3surfaceContainer = pick("surface_container", root.m3colors.m3surfaceContainer);
        root.m3colors.m3surfaceContainerHigh = pick("surface_container_high", root.m3colors.m3surfaceContainerHigh);
        root.m3colors.m3surfaceContainerHighest = pick("surface_container_highest", root.m3colors.m3surfaceContainerHighest);
        root.m3colors.m3onSurface = pick("on_surface", root.m3colors.m3onSurface);
        root.m3colors.m3surfaceVariant = pick("surface_variant", root.m3colors.m3surfaceVariant);
        root.m3colors.m3onSurfaceVariant = pick("on_surface_variant", root.m3colors.m3onSurfaceVariant);
        root.m3colors.m3inverseSurface = pick("inverse_surface", root.m3colors.m3inverseSurface);
        root.m3colors.m3inverseOnSurface = pick("inverse_on_surface", root.m3colors.m3inverseOnSurface);
        root.m3colors.m3outline = pick("outline", root.m3colors.m3outline);
        root.m3colors.m3outlineVariant = pick("outline_variant", root.m3colors.m3outlineVariant);
        root.m3colors.m3shadow = pick("shadow", root.m3colors.m3shadow);
    }

    // Releitura sob demanda. O FileView não acompanha de forma confiável as
    // reescritas do Wayle, então o overview relê ao abrir.
    function refresh() {
        matugenFile.reload();
    }
}
