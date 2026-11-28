import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';

/// Widget metadata for one Flutter semantics node (INS-6.3).
///
/// The values come from the in-app widget inspector, so they are only
/// populated in debug and profile builds. Source locations additionally need
/// debug-mode widget creation tracking; profile builds keep the type and key.
class ImpresarioWidgetInfo {
  const ImpresarioWidgetInfo({
    required this.type,
    required this.key,
    required this.sourceLocation,
  });

  /// Runtime type of the closest user-created widget, e.g. `ElevatedButton`.
  final String type;

  /// The widget's [Key] rendered as text, or an empty string.
  final String key;

  /// `file:line:column` for the widget creation site, or an empty string.
  final String sourceLocation;

  Map<String, Object?> toJson() {
    return <String, Object?>{
      'widget_type': type,
      'widget_key': key,
      'source_location': sourceLocation,
    };
  }
}

/// Collects widget metadata keyed by Flutter semantics node id.
///
/// Returns an empty map in release builds and when no widget tree is mounted.
/// The walk is only performed when the caller opts in through
/// `include_widgets`, so ordinary snapshots keep their previous cost.
Map<int, ImpresarioWidgetInfo> captureWidgetInfo() {
  if (kReleaseMode) {
    return const <int, ImpresarioWidgetInfo>{};
  }
  final root = WidgetsBinding.instance.rootElement;
  if (root == null) {
    return const <int, ImpresarioWidgetInfo>{};
  }
  final result = <int, ImpresarioWidgetInfo>{};
  // Creation locations are only exposed through the inspector's serialization
  // delegate. It is marked visible-for-testing but is the stable public entry
  // point for this data across the Flutter versions this package supports.
  // ignore: invalid_use_of_visible_for_testing_member
  final delegate = InspectorSerializationDelegate(
    service: WidgetInspectorService.instance,
    subtreeDepth: 0,
  );
  void visit(Element element) {
    final renderObject = element is RenderObjectElement
        ? element.renderObject
        : null;
    final semantics = renderObject?.debugSemantics;
    if (semantics != null) {
      final chosen = _preferredElement(element);
      result[semantics.id] = _widgetInfo(chosen, delegate);
    }
    element.visitChildren(visit);
  }

  visit(root);
  return result;
}

/// Prefers the user-created widget that owns or wraps the semantics node.
///
/// A `Semantics` wrapper (including `ImpresarioTag`) usually owns the node, so
/// first look for the closest user-created descendant (the button or text the
/// caller wrote), then fall back to the closest user-created ancestor and
/// finally the owner itself.
Element _preferredElement(Element owner) {
  if (_isSemanticsWrapper(owner.widget)) {
    final descendant = _firstLocalDescendant(owner);
    if (descendant != null) {
      return descendant;
    }
  }
  if (_isLocal(owner)) {
    return owner;
  }
  final descendant = _firstLocalDescendant(owner);
  if (descendant != null) {
    return descendant;
  }
  Element? ancestor;
  owner.visitAncestorElements((Element element) {
    if (_isLocal(element)) {
      ancestor = element;
      return false;
    }
    return true;
  });
  return ancestor ?? owner;
}

Element? _firstLocalDescendant(Element owner) {
  Element? found;
  void find(Element element) {
    if (found != null) {
      return;
    }
    if (_isLocal(element) && !_isSemanticsWrapper(element.widget)) {
      found = element;
      return;
    }
    element.visitChildren(find);
  }

  owner.visitChildren(find);
  return found;
}

bool _isLocal(Element element) {
  // Available in debug and profile builds for widgets. The app package and
  // path dependencies count as local, which is why semantics wrappers are
  // skipped explicitly.
  return debugIsWidgetLocalCreation(element.widget);
}

bool _isSemanticsWrapper(Widget widget) {
  return widget is Semantics ||
      widget is MergeSemantics ||
      widget is ExcludeSemantics ||
      widget is IndexedSemantics;
}

ImpresarioWidgetInfo _widgetInfo(
  Element element,
  // ignore: invalid_use_of_visible_for_testing_member
  InspectorSerializationDelegate delegate,
) {
  final widget = element.widget;
  var location = '';
  assert(() {
    try {
      final json = element.toDiagnosticsNode().toJsonMap(delegate);
      final creation = json['creationLocation'];
      if (creation is Map<Object?, Object?>) {
        final file = creation['file'];
        final line = creation['line'];
        final column = creation['column'];
        if (file is String && file.isNotEmpty && line is int) {
          location = column is int ? '$file:$line:$column' : '$file:$line';
        }
      }
    } catch (_) {
      // Diagnostics are best-effort; never fail a snapshot for enrichment.
    }
    return true;
  }());
  return ImpresarioWidgetInfo(
    type: widget.runtimeType.toString(),
    key: widget.key?.toString() ?? '',
    sourceLocation: location,
  );
}
