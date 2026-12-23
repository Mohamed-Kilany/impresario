// node_modules/preact/dist/preact.module.js
var n;
var l$1;
var u$2;
var i$1;
var r$1;
var o$1;
var e$1;
var f$2;
var c$1;
var a$1;
var s$1;
var h;
var p$1;
var v$1;
var d = {};
var w$1 = [];
var _ = /acit|ex(?:s|g|n|p|$)|rph|grid|ows|mnc|ntw|ine[ch]|zoo|^ord|itera/i;
var g = Array.isArray;
function m$1(n, l) {
	for (var u in l) n[u] = l[u];
	return n;
}
function b(n) {
	n && n.parentNode && n.parentNode.removeChild(n);
}
function k$1(l, u, t) {
	var i, r, o, e = {};
	for (o in u) "key" == o ? i = u[o] : "ref" == o ? r = u[o] : e[o] = u[o];
	if (arguments.length > 2 && (e.children = arguments.length > 3 ? n.call(arguments, 2) : t), "function" == typeof l && null != l.defaultProps) for (o in l.defaultProps) void 0 === e[o] && (e[o] = l.defaultProps[o]);
	return x(l, e, i, r, null);
}
function x(n, t, i, r, o) {
	var e = {
		type: n,
		props: t,
		key: i,
		ref: r,
		__k: null,
		__: null,
		__b: 0,
		__e: null,
		__c: null,
		constructor: void 0,
		__v: null == o ? ++u$2 : o,
		__i: -1,
		__u: 0
	};
	return null == o && null != l$1.vnode && l$1.vnode(e), e;
}
function S(n) {
	return n.children;
}
function C$1(n, l) {
	this.props = n, this.context = l;
}
function $(n, l) {
	if (null == l) return n.__ ? $(n.__, n.__i + 1) : null;
	for (var u; l < n.__k.length; l++) if (null != (u = n.__k[l]) && null != u.__e) return u.__e;
	return "function" == typeof n.type ? $(n) : null;
}
function I(n) {
	if (n.__P && n.__d) {
		var u = n.__v, t = u.__e, i = [], r = [], o = m$1({}, u);
		o.__v = u.__v + 1, l$1.vnode && l$1.vnode(o), q(n.__P, o, u, n.__n, n.__P.namespaceURI, 32 & u.__u ? [t] : null, i, null == t ? $(u) : t, !!(32 & u.__u), r), o.__v = u.__v, o.__.__k[o.__i] = o, D(i, o, r), u.__e = u.__ = null, o.__e != t && P(o);
	}
}
function P(n) {
	if (null != (n = n.__) && null != n.__c) return n.__e = n.__c.base = null, n.__k.some(function(l) {
		if (null != l && null != l.__e) return n.__e = n.__c.base = l.__e;
	}), P(n);
}
function A$1(n) {
	(!n.__d && (n.__d = !0) && i$1.push(n) && !H.__r++ || r$1 != l$1.debounceRendering) && ((r$1 = l$1.debounceRendering) || o$1)(H);
}
function H() {
	try {
		for (var n, l = 1; i$1.length;) i$1.length > l && i$1.sort(e$1), n = i$1.shift(), l = i$1.length, I(n);
	} finally {
		i$1.length = H.__r = 0;
	}
}
function L(n, l, u, t, i, r, o, e, f, c, a) {
	var s, h, p, v, y, _, g = t && t.__k || w$1, m = l.length;
	for (f = T$1(u, l, g, f, m), s = 0; s < m; s++) null != (p = u.__k[s]) && (h = -1 != p.__i && g[p.__i] || d, p.__i = s, _ = q(n, p, h, i, r, o, e, f, c, a), v = p.__e, p.ref && h.ref != p.ref && (h.ref && J(h.ref, null, p), a.push(p.ref, p.__c || v, p)), null == y && null != v && (y = v), 4 & p.__u ? (f = j$1(p, f, n), h.__e && (h.__e = null)) : "function" == typeof p.type && void 0 !== _ ? f = _ : v && (f = v.nextSibling), p.__u &= -7);
	return u.__e = y, f;
}
function T$1(n, l, u, t, i) {
	var r, o, e, f, c, a = u.length, s = a, h = 0;
	for (n.__k = new Array(i), r = 0; r < i; r++) null != (o = l[r]) && "boolean" != typeof o && "function" != typeof o ? ("string" == typeof o || "number" == typeof o || "bigint" == typeof o || o.constructor == String ? o = n.__k[r] = x(null, o, null, null, null) : g(o) ? o = n.__k[r] = x(S, { children: o }, null, null, null) : void 0 === o.constructor && o.__b > 0 ? o = n.__k[r] = x(o.type, o.props, o.key, o.ref ? o.ref : null, o.__v) : n.__k[r] = o, f = r + h, o.__ = n, o.__b = n.__b + 1, e = null, -1 != (c = o.__i = O(o, u, f, s)) && (s--, (e = u[c]) && (e.__u |= 2)), null == e || null == e.__v ? (-1 == c && (i > a ? h-- : i < a && h++), "function" != typeof o.type && (o.__u |= 4)) : c != f && (c == f - 1 ? h-- : c == f + 1 ? h++ : (c > f ? h-- : h++, o.__u |= 4))) : n.__k[r] = null;
	if (s) for (r = 0; r < a; r++) null != (e = u[r]) && 0 == (2 & e.__u) && (e.__e == t && (t = $(e)), K(e, e));
	return t;
}
function j$1(n, l, u) {
	var t, i;
	if ("function" == typeof n.type) {
		for (t = n.__k, i = 0; t && i < t.length; i++) t[i] && (t[i].__ = n, l = j$1(t[i], l, u));
		return l;
	}
	n.__e != l && (l && n.type && !l.parentNode && (l = $(n)), l = u.insertBefore(n.__e, l || null));
	do
		l = l && l.nextSibling;
	while (null != l && 8 == l.nodeType);
	return l;
}
function O(n, l, u, t) {
	var i, r, o, e = n.key, f = n.type, c = l[u], a = null != c && 0 == (2 & c.__u);
	if (null === c && null == e || a && e == c.key && f == c.type) return u;
	if (t > (a ? 1 : 0)) {
		for (i = u - 1, r = u + 1; i >= 0 || r < l.length;) if (null != (c = l[o = i >= 0 ? i-- : r++]) && 0 == (2 & c.__u) && e == c.key && f == c.type) return o;
	}
	return -1;
}
function z$1(n, l, u) {
	"-" == l[0] ? n.setProperty(l, null == u ? "" : u) : n[l] = null == u ? "" : "number" != typeof u || _.test(l) ? u : u + "px";
}
function N(n, l, u, t, i) {
	var r, o;
	n: if ("style" == l) if ("string" == typeof u) n.style.cssText = u;
	else {
		if ("string" == typeof t && (n.style.cssText = t = ""), t) for (l in t) u && l in u || z$1(n.style, l, "");
		if (u) for (l in u) t && u[l] == t[l] || z$1(n.style, l, u[l]);
	}
	else if ("o" == l[0] && "n" == l[1]) r = l != (l = l.replace(s$1, "$1")), o = l.toLowerCase(), l = o in n || "onFocusOut" == l || "onFocusIn" == l ? o.slice(2) : l.slice(2), n.l || (n.l = {}), n.l[l + r] = u, u ? t ? u[a$1] = t[a$1] : (u[a$1] = h, n.addEventListener(l, r ? v$1 : p$1, r)) : n.removeEventListener(l, r ? v$1 : p$1, r);
	else {
		if ("http://www.w3.org/2000/svg" == i) l = l.replace(/xlink(H|:h)/, "h").replace(/sName$/, "s");
		else if ("width" != l && "height" != l && "href" != l && "list" != l && "form" != l && "tabIndex" != l && "download" != l && "rowSpan" != l && "colSpan" != l && "role" != l && "popover" != l && l in n) try {
			n[l] = null == u ? "" : u;
			break n;
		} catch (n) {}
		"function" == typeof u || (null == u || !1 === u && "-" != l[4] ? n.removeAttribute(l) : n.setAttribute(l, "popover" == l && 1 == u ? "" : u));
	}
}
function V(n) {
	return function(u) {
		if (this.l) {
			var t = this.l[u.type + n];
			if (null == u[c$1]) u[c$1] = h++;
			else if (u[c$1] < t[a$1]) return;
			return t(l$1.event ? l$1.event(u) : u);
		}
	};
}
function q(n, u, t, i, r, o, e, f, c, a) {
	var s, h, p, v, y, d, _, k, x, M, I, P, A, H, T, j, F = u.type;
	if (void 0 !== u.constructor) return null;
	128 & t.__u && (c = !!(32 & t.__u), o = [f = u.__e = t.__e]), (s = l$1.__b) && s(u);
	n: if ("function" == typeof F) {
		h = e.length;
		try {
			if (x = u.props, M = F.prototype && F.prototype.render, I = (s = F.contextType) && i[s.__c], P = s ? I ? I.props.value : s.__ : i, t.__c ? k = (p = u.__c = t.__c).__ = p.__E : (M ? u.__c = p = new F(x, P) : (u.__c = p = new C$1(x, P), p.constructor = F, p.render = Q), I && I.sub(p), p.state || (p.state = {}), p.__n = i, v = p.__d = !0, p.__h = [], p._sb = []), M && null == p.__s && (p.__s = p.state), M && null != F.getDerivedStateFromProps && (p.__s == p.state && (p.__s = m$1({}, p.__s)), m$1(p.__s, F.getDerivedStateFromProps(x, p.__s))), y = p.props, d = p.state, p.__v = u, v) M && null == F.getDerivedStateFromProps && null != p.componentWillMount && p.componentWillMount(), M && null != p.componentDidMount && p.__h.push(p.componentDidMount);
			else {
				if (M && null == F.getDerivedStateFromProps && x !== y && null != p.componentWillReceiveProps && p.componentWillReceiveProps(x, P), u.__v == t.__v || !p.__e && null != p.shouldComponentUpdate && !1 === p.shouldComponentUpdate(x, p.__s, P)) {
					u.__v != t.__v && (p.props = x, p.state = p.__s, p.__d = !1), u.__e = t.__e, u.__k = t.__k, u.__k.some(function(n) {
						n && (n.__ = u);
					}), w$1.push.apply(p.__h, p._sb), p._sb = [], p.__h.length && e.push(p), f = $(t);
					break n;
				}
				null != p.componentWillUpdate && p.componentWillUpdate(x, p.__s, P), M && null != p.componentDidUpdate && p.__h.push(function() {
					p.componentDidUpdate(y, d, _);
				});
			}
			if (p.context = P, p.props = x, p.__P = n, p.__e = !1, A = l$1.__r, H = 0, M) p.state = p.__s, p.__d = !1, A && A(u), s = p.render(p.props, p.state, p.context), w$1.push.apply(p.__h, p._sb), p._sb = [];
			else do
				p.__d = !1, A && A(u), s = p.render(p.props, p.state, p.context), p.state = p.__s;
			while (p.__d && ++H < 25);
			p.state = p.__s, null != p.getChildContext && (i = m$1(m$1({}, i), p.getChildContext())), M && !v && null != p.getSnapshotBeforeUpdate && (_ = p.getSnapshotBeforeUpdate(y, d)), T = null != s && s.type === S && null == s.key ? E(s.props.children) : s, f = L(n, g(T) ? T : [T], u, t, i, r, o, e, f, c, a), p.base = u.__e, u.__u &= -161, p.__h.length && e.push(p), k && (p.__E = p.__ = null);
		} catch (n) {
			if (e.length = h, u.__v = null, c || null != o) {
				if (n.then) {
					for (u.__u |= c ? 160 : 128; f && 8 == f.nodeType && f.nextSibling;) f = f.nextSibling;
					null != o && (o[o.indexOf(f)] = null), u.__e = f;
				} else if (null != o) for (j = o.length; j--;) b(o[j]);
			} else u.__e = t.__e;
			u.__k ??= t.__k || [], n.then || B$1(u), l$1.__e(n, u, t);
		}
	} else null == o && u.__v == t.__v ? (u.__k = t.__k, u.__e = t.__e) : f = u.__e = G(t.__e, u, t, i, r, o, e, c, a);
	return (s = l$1.diffed) && s(u), 128 & u.__u ? void 0 : f;
}
function B$1(n) {
	n && (n.__c && (n.__c.__e = !0), n.__k && n.__k.some(B$1));
}
function D(n, u, t) {
	for (var i = 0; i < t.length; i++) J(t[i], t[++i], t[++i]);
	l$1.__c && l$1.__c(u, n), n.some(function(u) {
		try {
			n = u.__h, u.__h = [], n.some(function(n) {
				n.call(u);
			});
		} catch (n) {
			l$1.__e(n, u.__v);
		}
	});
}
function E(n) {
	return "object" != typeof n || null == n || n.__b > 0 ? n : g(n) ? n.map(E) : void 0 !== n.constructor ? null : m$1({}, n);
}
function G(u, t, i, r, o, e, f, c, a) {
	var s, h, p, v, y, w, _, m = i.props || d, k = t.props, x = t.type;
	if ("svg" == x ? o = "http://www.w3.org/2000/svg" : "math" == x ? o = "http://www.w3.org/1998/Math/MathML" : o || (o = "http://www.w3.org/1999/xhtml"), null != e) {
		for (s = 0; s < e.length; s++) if ((y = e[s]) && "setAttribute" in y == !!x && (x ? y.localName == x : 3 == y.nodeType)) {
			u = y, e[s] = null;
			break;
		}
	}
	if (null == u) {
		if (null == x) return document.createTextNode(k);
		u = document.createElementNS(o, x, k.is && k), c && (l$1.__m && l$1.__m(t, e), c = !1), e = null;
	}
	if (null == x) m === k || c && u.data == k || (u.data = k);
	else {
		if (e = "textarea" == x && null != k.defaultValue ? null : e && n.call(u.childNodes), !c && null != e) for (m = {}, s = 0; s < u.attributes.length; s++) m[(y = u.attributes[s]).name] = y.value;
		for (s in m) y = m[s], "dangerouslySetInnerHTML" == s ? p = y : "children" == s || s in k || "value" == s && "defaultValue" in k || "checked" == s && "defaultChecked" in k || N(u, s, null, y, o);
		for (s in k) y = k[s], "children" == s ? v = y : "dangerouslySetInnerHTML" == s ? h = y : "value" == s ? w = y : "checked" == s ? _ = y : c && "function" != typeof y || m[s] === y || N(u, s, y, m[s], o);
		if (h) c || p && (h.__html == p.__html || h.__html == u.innerHTML) || (u.innerHTML = h.__html), t.__k = [];
		else if (p && (u.innerHTML = ""), L("template" == t.type ? u.content : u, g(v) ? v : [v], t, i, r, "foreignObject" == x ? "http://www.w3.org/1999/xhtml" : o, e, f, e ? e[0] : i.__k && $(i, 0), c, a), null != e) for (s = e.length; s--;) b(e[s]);
		c && "textarea" != x || (s = "value", "progress" == x && null == w ? u.removeAttribute("value") : null != w && (w !== u[s] || "progress" == x && !w || "option" == x && w != m[s]) && N(u, s, w, m[s], o), s = "checked", null != _ && _ != u[s] && N(u, s, _, m[s], o));
	}
	return u;
}
function J(n, u, t) {
	try {
		if ("function" == typeof n) {
			var i = "function" == typeof n.__u;
			i && n.__u(), i && null == u || (n.__u = n(u));
		} else n.current = u;
	} catch (n) {
		l$1.__e(n, t);
	}
}
function K(n, u, t) {
	var i, r;
	if (l$1.unmount && l$1.unmount(n), (i = n.ref) && (i.current && i.current != n.__e || J(i, null, u)), null != (i = n.__c)) {
		if (i.componentWillUnmount) try {
			i.componentWillUnmount();
		} catch (n) {
			l$1.__e(n, u);
		}
		i.base = i.__P = i.__n = null;
	}
	if (i = n.__k) for (r = 0; r < i.length; r++) i[r] && K(i[r], u, t || "function" != typeof n.type);
	t || b(n.__e), n.__c = n.__ = n.__e = void 0;
}
function Q(n, l, u) {
	return this.constructor(n, u);
}
function R(u, t, i) {
	var r, o, e, f;
	t == document && (t = document.documentElement), l$1.__ && l$1.__(u, t), o = (r = "function" == typeof i) ? null : i && i.__k || t.__k, e = [], f = [], q(t, u = (!r && i || t).__k = k$1(S, null, [u]), o || d, d, t.namespaceURI, !r && i ? [i] : o ? null : t.firstChild ? n.call(t.childNodes) : null, e, !r && i ? i : o ? o.__e : t.firstChild, r, f), D(e, u, f), u.props.children = null;
}
n = w$1.slice, l$1 = { __e: function(n, l, u, t) {
	for (var i, r, o; l = l.__;) if ((i = l.__c) && !i.__) try {
		if ((r = i.constructor) && null != r.getDerivedStateFromError && (i.setState(r.getDerivedStateFromError(n)), o = i.__d), null != i.componentDidCatch && (i.componentDidCatch(n, t || {}), o = i.__d), o) return i.__E = i;
	} catch (l) {
		n = l;
	}
	throw n;
} }, u$2 = 0, C$1.prototype.setState = function(n, l) {
	var u = null != this.__s && this.__s != this.state ? this.__s : this.__s = m$1({}, this.state);
	"function" == typeof n && (n = n(m$1({}, u), this.props)), n && m$1(u, n), null != n && this.__v && (l && this._sb.push(l), A$1(this));
}, C$1.prototype.forceUpdate = function(n) {
	this.__v && (this.__e = !0, n && this.__h.push(n), A$1(this));
}, C$1.prototype.render = S, i$1 = [], o$1 = "function" == typeof Promise ? Promise.prototype.then.bind(Promise.resolve()) : setTimeout, e$1 = function(n, l) {
	return n.__v.__b - l.__v.__b;
}, H.__r = 0, f$2 = Math.random().toString(8), c$1 = "__d" + f$2, a$1 = "__a" + f$2, s$1 = /(PointerCapture)$|Capture$/i, h = 0, p$1 = V(!1), v$1 = V(!0);
// node_modules/preact/hooks/dist/hooks.module.js
var t;
var r;
var u$1;
var i;
var o = 0;
var f$1 = [];
var c = l$1;
var e = c.__b;
var a = c.__r;
var v = c.diffed;
var l = c.__c;
var m = c.unmount;
var p = c.__;
function s(n, t) {
	c.__h && c.__h(r, n, o || t), o = 0;
	var u = r.__H || (r.__H = {
		__: [],
		__h: []
	});
	return n >= u.__.length && u.__.push({}), u.__[n];
}
function A(n) {
	return o = 5, T(function() {
		return { current: n };
	}, []);
}
function T(n, r) {
	var u = s(t++, 7);
	return C(u.__H, r) && (u.__ = n(), u.__H = r, u.__h = n), u.__;
}
function j() {
	for (var n; n = f$1.shift();) {
		var t = n.__H;
		if (n.__P && t) try {
			t.__h.some(z), t.__h.some(B), t.__h = [];
		} catch (r) {
			t.__h = [], c.__e(r, n.__v);
		}
	}
}
c.__b = function(n) {
	r = null, e && e(n);
}, c.__ = function(n, t) {
	n && t.__k && t.__k.__m && (n.__m = t.__k.__m), p && p(n, t);
}, c.__r = function(n) {
	a && a(n), t = 0;
	var i = (r = n.__c).__H;
	i && (u$1 === r ? (i.__h = [], r.__h = [], i.__.some(function(n) {
		n.__N && (n.__ = n.__N), n.u = n.__N = void 0;
	})) : (i.__h.some(z), i.__h.some(B), i.__h = [], t = 0)), u$1 = r;
}, c.diffed = function(n) {
	v && v(n);
	var t = n.__c;
	t && t.__H && (t.__H.__h.length && (1 !== f$1.push(t) && i === c.requestAnimationFrame || ((i = c.requestAnimationFrame) || w)(j)), t.__H.__.some(function(n) {
		n.u && (n.__H = n.u, n.u = void 0);
	})), u$1 = r = null;
}, c.__c = function(n, t) {
	t.some(function(n) {
		try {
			n.__h.some(z), n.__h = n.__h.filter(function(n) {
				return !n.__ || B(n);
			});
		} catch (r) {
			t.some(function(n) {
				n.__h && (n.__h = []);
			}), t = [], c.__e(r, n.__v);
		}
	}), l && l(n, t);
}, c.unmount = function(n) {
	m && m(n);
	var t, r = n.__c;
	r && r.__H && (r.__H.__.some(function(n) {
		try {
			z(n);
		} catch (n) {
			t = n;
		}
	}), r.__H = void 0, t && c.__e(t, r.__v));
};
var k = "function" == typeof requestAnimationFrame;
function w(n) {
	var t, r = function() {
		clearTimeout(u), k && cancelAnimationFrame(t), setTimeout(n);
	}, u = setTimeout(r, 35);
	k && (t = requestAnimationFrame(r));
}
function z(n) {
	var t = r, u = n.__c;
	"function" == typeof u && (n.__c = void 0, u()), r = t;
}
function B(n) {
	var t = r;
	n.__c = n.__(), r = t;
}
function C(n, t) {
	return !n || n.length !== t.length || t.some(function(t, r) {
		return t !== n[r];
	});
}
// node_modules/preact/jsx-runtime/dist/jsxRuntime.module.js
var f = 0;
function u(e, t, n, o, i, u) {
	t || (t = {});
	var a, c, p = t;
	if ("ref" in p) for (c in p = {}, t) "ref" == c ? a = t[c] : p[c] = t[c];
	var l = {
		type: e,
		props: p,
		key: n,
		ref: a,
		__k: null,
		__: null,
		__b: 0,
		__e: null,
		__c: null,
		constructor: void 0,
		__v: --f,
		__i: -1,
		__u: 0,
		__source: i,
		__self: u
	};
	if ("function" == typeof e && (a = e.defaultProps)) for (c in a) void 0 === p[c] && (p[c] = a[c]);
	return l$1.vnode && l$1.vnode(l), l;
}
// src/components.tsx
function TreeRowItem(props) {
	const { row, selectedId, hoverId, matchIds, onToggle, onSelect, onHover } = props;
	const node = row.node;
	const name = node.name || node.text || node.label || node.placeholder || node.value || "";
	const displayName = name.length > 90 ? name.slice(0, 90) + "…" : name;
	const classes = ["tree-row"];
	if (node.id === selectedId) classes.push("selected");
	if (node.id === hoverId) classes.push("hover");
	if (matchIds.has(node.id)) classes.push("match");
	if (node.visible_fraction === 0) classes.push("offscreen");
	const badges = [];
	if (node.state && node.state.focused) badges.push({
		text: "focus",
		tone: "focused"
	});
	if (node.state && node.state.selected) badges.push({
		text: "selected",
		tone: "selected"
	});
	if (node.state && node.state.checked === true) badges.push({ text: "checked" });
	if (node.state && node.state.disabled) badges.push({
		text: "disabled",
		tone: "disabled"
	});
	if (node.secure) badges.push({ text: "secure" });
	if (node.children_hidden_count) badges.push({ text: "+" + node.children_hidden_count });
	const bounds = node.bounds ? Math.round(node.bounds.x) + "," + Math.round(node.bounds.y) + " " + Math.round(node.bounds.w) + "x" + Math.round(node.bounds.h) : "";
	const title = [
		"e" + node.id,
		node.role || "generic",
		node.name || node.text || "",
		node.test_id ? "testid=" + node.test_id : "",
		bounds
	].filter(Boolean).join("  ");
	return /* @__PURE__ */ u("div", {
		class: classes.join(" "),
		role: "treeitem",
		"aria-level": row.depth + 1,
		"aria-selected": node.id === selectedId ? "true" : "false",
		"aria-expanded": row.hasChildren ? row.expanded ? "true" : "false" : void 0,
		tabIndex: -1,
		"data-id": String(node.id),
		style: { paddingLeft: 6 + row.depth * 14 + "px" },
		title,
		onClick: (event) => {
			event.stopPropagation();
			onSelect(node.id);
		},
		onDblClick: (event) => {
			event.stopPropagation();
			onToggle(node.id);
		},
		onMouseEnter: () => onHover(node.id),
		onMouseLeave: () => onHover(0),
		children: [
			/* @__PURE__ */ u("span", {
				class: "twisty",
				onClick: row.hasChildren ? (event) => {
					event.stopPropagation();
					onToggle(node.id);
				} : void 0,
				children: row.hasChildren ? row.expanded ? "▾" : "▸" : "·"
			}),
			/* @__PURE__ */ u("span", {
				class: "role",
				children: node.role || "generic"
			}),
			/* @__PURE__ */ u("span", {
				class: "name",
				title: name,
				children: displayName
			}),
			badges.length ? /* @__PURE__ */ u("span", {
				class: "badges",
				children: badges.map((badge, index) => /* @__PURE__ */ u("span", {
					class: "badge" + (badge.tone ? " " + badge.tone : ""),
					children: badge.text
				}, index))
			}) : null,
			/* @__PURE__ */ u("span", {
				class: "ref",
				children: "e" + node.id
			})
		]
	});
}
function TreeView(props) {
	if (!props.rows.length) return /* @__PURE__ */ u("div", {
		class: "tree-empty",
		children: props.emptyMessage
	});
	const visible = [];
	for (let index = props.start; index < props.end; index += 1) {
		const row = props.rows[index];
		if (row) visible.push(row);
	}
	return /* @__PURE__ */ u(S, { children: [/* @__PURE__ */ u("div", {
		class: "tree-spacer",
		style: { height: props.totalHeight + "px" }
	}), /* @__PURE__ */ u("div", {
		class: "tree-layer",
		style: { transform: "translateY(" + props.offsetY + "px)" },
		children: visible.map((row) => /* @__PURE__ */ u(TreeRowItem, {
			row,
			selectedId: props.selectedId,
			hoverId: props.hoverId,
			matchIds: props.matchIds,
			onToggle: props.onToggle,
			onSelect: props.onSelect,
			onHover: props.onHover
		}, row.node.id))
	})] });
}
function renderTreeView(parent, props) {
	R(/* @__PURE__ */ u(TreeView, { ...props }), parent);
}
function PaletteList(props) {
	if (!props.items.length) return /* @__PURE__ */ u("div", {
		class: "palette-empty",
		children: [
			"No commands match “",
			props.query,
			"”."
		]
	});
	return /* @__PURE__ */ u(S, { children: props.items.map((command, index) => /* @__PURE__ */ u("button", {
		type: "button",
		class: "palette-item" + (index === props.activeIndex ? " is-active" : ""),
		role: "option",
		"aria-selected": index === props.activeIndex ? "true" : "false",
		onClick: () => props.onRun(index),
		children: [
			/* @__PURE__ */ u("span", {
				class: "glyph",
				children: command.glyph || "•"
			}),
			/* @__PURE__ */ u("span", {
				class: "label",
				children: command.label
			}),
			/* @__PURE__ */ u("span", {
				class: "group",
				children: command.group
			})
		]
	}, command.label + "|" + command.group)) });
}
function renderPaletteList(parent, props) {
	R(/* @__PURE__ */ u(PaletteList, { ...props }), parent);
}
function LocatorResultView(props) {
	const matches = props.matches || [];
	return /* @__PURE__ */ u(S, { children: [/* @__PURE__ */ u("div", {
		class: "result-summary",
		children: props.summary.map(([label, tone], index) => /* @__PURE__ */ u("span", {
			class: "result-chip" + (tone ? " " + tone : ""),
			children: label
		}, index))
	}), matches.length ? /* @__PURE__ */ u("div", {
		class: "match-list",
		children: matches.map((match, index) => {
			const rawRef = String(match.id);
			return /* @__PURE__ */ u("button", {
				type: "button",
				class: "match-link",
				onClick: () => props.onSelectMatch(match),
				children: [
					/* @__PURE__ */ u("span", {
						class: "ref",
						children: rawRef.startsWith("e") ? rawRef : "e" + rawRef
					}),
					/* @__PURE__ */ u("span", {
						class: "role",
						children: match.role || "node"
					}),
					/* @__PURE__ */ u("span", {
						class: "name",
						children: (match.name || "") + (match.visible ? "" : " · offscreen")
					})
				]
			}, rawRef + ":" + index);
		})
	}) : null] });
}
function renderLocatorResultView(parent, props) {
	R(/* @__PURE__ */ u(LocatorResultView, { ...props }), parent);
}
function LocatorMessage(props) {
	return /* @__PURE__ */ u(S, { children: props.text });
}
function renderLocatorMessage(parent, tone, text) {
	parent.className = "result " + tone;
	R(/* @__PURE__ */ u(LocatorMessage, { text }), parent);
}
function clearLocatorResult(parent) {
	R(null, parent);
}
function SuggestionsView(props) {
	if (!props.suggestions.length) return /* @__PURE__ */ u(S, { children: props.selectedId ? "No ranked locator candidates for this element." : "Select an element to rank locator candidates." });
	return /* @__PURE__ */ u(S, { children: props.suggestions.map((suggestion, index) => /* @__PURE__ */ u("div", {
		class: "suggestion-row",
		children: [/* @__PURE__ */ u("button", {
			type: "button",
			class: "suggestion",
			title: (suggestion.notes || []).join("; "),
			onClick: () => props.onPick(suggestion),
			children: [
				/* @__PURE__ */ u("span", {
					class: "score",
					children: String(index + 1).padStart(2, "0")
				}),
				/* @__PURE__ */ u("code", { children: suggestion.locator }),
				/* @__PURE__ */ u("span", {
					class: "score " + (suggestion.stable ? "stable" : "fragile"),
					children: suggestion.score + " · " + (suggestion.stable ? "stable" : "fragile")
				})
			]
		}), /* @__PURE__ */ u("button", {
			type: "button",
			class: "button button-secondary small copy",
			onClick: () => props.onCopy(suggestion),
			children: "Copy"
		})]
	}, index)) });
}
function renderSuggestionsView(parent, props) {
	R(/* @__PURE__ */ u(SuggestionsView, { ...props }), parent);
}
function clearSuggestionsView(parent) {
	R(null, parent);
}
function ComposerSuggestionsView(props) {
	if (!props.suggestions.length) {
		if (props.selectedId) return /* @__PURE__ */ u(S, { children: "No ranked candidates for this element." });
		return null;
	}
	return /* @__PURE__ */ u(S, { children: props.suggestions.slice(0, 5).map((suggestion, index) => /* @__PURE__ */ u("button", {
		type: "button",
		class: "composer-suggestion",
		title: (suggestion.notes || []).join("; "),
		onClick: () => props.onPick(suggestion),
		children: [/* @__PURE__ */ u("code", { children: suggestion.locator }), /* @__PURE__ */ u("span", {
			class: "score" + (suggestion.stable ? " stable" : " fragile"),
			children: suggestion.score + " · " + (suggestion.stable ? "stable" : "fragile")
		})]
	}, index)) });
}
function renderComposerSuggestionsView(parent, props) {
	R(/* @__PURE__ */ u(ComposerSuggestionsView, { ...props }), parent);
}
function ComposerRowsView(props) {
	if (!props.pieces.length) return /* @__PURE__ */ u(S, { children: props.allCount ? "No matching pieces." : "No pieces in this scene yet." });
	return /* @__PURE__ */ u(S, { children: props.pieces.map((piece) => {
		const raw = props.column ? props.selectorFor(piece, props.column.platform) : "";
		return /* @__PURE__ */ u("button", {
			type: "button",
			class: "composer-row" + (piece.name === props.activeRow ? " is-active" : ""),
			role: "option",
			"aria-selected": piece.name === props.activeRow ? "true" : "false",
			onClick: () => props.onSelect(piece.name),
			children: [/* @__PURE__ */ u("span", {
				class: "composer-row-name",
				children: piece.name
			}), /* @__PURE__ */ u("span", {
				class: "composer-row-meta",
				children: "#" + (piece.index || 0) + (props.column ? raw ? " · filled" : " · empty" : "")
			})]
		}, piece.name);
	}) });
}
function renderComposerRowsView(parent, props) {
	R(/* @__PURE__ */ u(ComposerRowsView, { ...props }), parent);
}
function ComposerColumnsView(props) {
	return /* @__PURE__ */ u(S, { children: [
		props.columns.length ? /* @__PURE__ */ u("div", {
			class: "column-chips",
			children: props.columns.map((column) => /* @__PURE__ */ u("button", {
				type: "button",
				class: "column-chip" + (column.name === props.activeColumn ? " is-active" : ""),
				title: column.platform || "",
				"aria-pressed": column.name === props.activeColumn ? "true" : "false",
				onClick: () => props.onSelectColumn(column.name),
				children: column.name
			}, column.name))
		}) : null,
		props.showPlatformSelect ? /* @__PURE__ */ u("select", {
			id: "composer-platform",
			"aria-label": "Platform for column resolution",
			onChange: (event) => props.onPlatformChange(event.currentTarget.value),
			children: [/* @__PURE__ */ u("option", {
				value: "",
				selected: props.composerPlatformValue === "",
				children: "Choose a platform"
			}), props.platforms.map((value) => /* @__PURE__ */ u("option", {
				value,
				selected: value === props.composerPlatformValue,
				children: value
			}, value))]
		}) : null,
		/* @__PURE__ */ u("div", {
			class: "composer-column-hint muted",
			children: props.hint
		}),
		props.addPlatform ? /* @__PURE__ */ u("button", {
			type: "button",
			class: "button button-secondary small",
			onClick: () => props.onAddColumn(props.addPlatform),
			children: "Add " + props.addPlatform + " column"
		}) : null
	] });
}
function renderComposerColumnsView(parent, props) {
	R(/* @__PURE__ */ u(ComposerColumnsView, { ...props }), parent);
}
function SceneTable(props) {
	const renameInput = A(null);
	if (!props.hasScene) return /* @__PURE__ */ u(S, { children: "Open a scene to see its rows." });
	if (!props.hasColumns) return /* @__PURE__ */ u(S, { children: "This scene has no platform columns. Add one in the composer." });
	return /* @__PURE__ */ u("table", { children: [/* @__PURE__ */ u("thead", { children: /* @__PURE__ */ u("tr", { children: [
		/* @__PURE__ */ u("th", { children: "Piece" }),
		/* @__PURE__ */ u("th", { children: "Index" }),
		props.columns.map((column) => /* @__PURE__ */ u("th", {
			title: column.platform || "",
			children: column.name
		}, column.name)),
		/* @__PURE__ */ u("th", { children: /* @__PURE__ */ u("span", {
			class: "sr-only",
			children: "Row actions"
		}) })
	] }) }), /* @__PURE__ */ u("tbody", { children: [!props.pieces.length ? /* @__PURE__ */ u("tr", { children: /* @__PURE__ */ u("td", {
		colSpan: props.columns.length + 3,
		class: "empty-cell",
		children: "No pieces yet. Select an element and preview a new row."
	}) }) : null, props.pieces.map((piece) => /* @__PURE__ */ u("tr", { children: [
		/* @__PURE__ */ u("td", { children: props.renamingRow === piece.name ? /* @__PURE__ */ u(S, { children: [
			/* @__PURE__ */ u("input", {
				class: "row-rename",
				value: piece.name,
				"aria-label": "New piece name",
				ref: renameInput,
				onKeyDown: (event) => {
					if (event.key === "Enter") {
						event.preventDefault();
						props.onRenameCommit(piece.name, event.currentTarget.value);
					} else if (event.key === "Escape") props.onRenameCancel();
				}
			}),
			/* @__PURE__ */ u("button", {
				type: "button",
				class: "button button-primary small row-action",
				onClick: () => props.onRenameCommit(piece.name, renameInput.current ? renameInput.current.value : piece.name),
				children: "Save"
			}),
			/* @__PURE__ */ u("button", {
				type: "button",
				class: "button button-secondary small row-action",
				onClick: props.onRenameCancel,
				children: "Cancel"
			})
		] }) : /* @__PURE__ */ u("code", { children: piece.name }) }),
		/* @__PURE__ */ u("td", { children: String(piece.index || 0) }),
		props.columns.map((column) => {
			const raw = props.selectorFor(piece, column.platform);
			const classes = ["cell"];
			if (!raw) classes.push("empty-cell");
			if (props.composerRow === piece.name && props.composerColumn === column.name) classes.push("picked");
			if (props.editColumn === column.name) classes.push("pending");
			return /* @__PURE__ */ u("td", {
				class: classes.join(" "),
				title: raw || "Empty cell — select an element, then click to fill",
				onClick: () => props.onSelectCell(piece.name, column.name, raw),
				children: raw || "—"
			}, column.name);
		}),
		/* @__PURE__ */ u("td", {
			class: "row-actions",
			children: [/* @__PURE__ */ u("button", {
				type: "button",
				class: "button button-secondary small row-action",
				onClick: () => props.onRenameStart(piece.name),
				children: "Rename"
			}), /* @__PURE__ */ u("button", {
				type: "button",
				class: "button button-secondary small row-action danger-text",
				onClick: () => props.onRemove(piece.name),
				children: "Remove"
			})]
		})
	] }, piece.name))] })] });
}
function renderSceneTableView(parent, props) {
	R(/* @__PURE__ */ u(SceneTable, { ...props }), parent);
}
// src/main.ts
var TOKEN = new URLSearchParams(window.location.search).get("token") || "";
var ROW_HEIGHT = 26;
var FILTER_DEBOUNCE_MS = 180;
var THEME_KEY = "impresario.inspector.theme";
var PANEL_KEY = "impresario.inspector.panel";
var DETAILS_TAB_KEY = "impresario.inspector.details-tab";
var FALLBACK_KEYS = [
	"ok",
	"enter",
	"back",
	"up",
	"down",
	"left",
	"right",
	"home",
	"menu",
	"play",
	"pause",
	"playpause",
	"rewind",
	"fastforward",
	"backspace",
	"volumeup",
	"volumedown",
	"mute",
	"channelup",
	"channeldown",
	"stop",
	"record",
	"info",
	"guide",
	"exit",
	"subtitle",
	"audio",
	"search",
	"settings",
	"red",
	"green",
	"yellow",
	"blue",
	"num0",
	"num1",
	"num2",
	"num3",
	"num4",
	"num5",
	"num6",
	"num7",
	"num8",
	"num9"
];
var state = {
	meta: null,
	status: null,
	snapshot: null,
	nodeIndex: /* @__PURE__ */ new Map(),
	pollMs: 250,
	frozen: false,
	freezeInitialized: false,
	eventsOk: false,
	events: null,
	selectedId: 0,
	selectedFingerprint: null,
	selectedNode: null,
	selectionStale: false,
	selectionOffscreen: false,
	detailsFor: 0,
	detailsKey: "",
	detailsSeq: 0,
	detailsStale: false,
	suggestions: [],
	hoverId: 0,
	matchIds: /* @__PURE__ */ new Set(),
	matchSource: "",
	locatorFilter: null,
	collapsed: /* @__PURE__ */ new Set(),
	filter: "",
	filterTimer: 0,
	filterSeq: 0,
	rows: [],
	pendingRevealId: 0,
	scene: null,
	sceneList: [],
	sceneStale: null,
	renamingRow: null,
	verification: null,
	edit: null,
	pendingOp: null,
	composer: {
		rowMode: "new",
		row: "",
		rowTouched: false,
		column: "",
		columnTouched: false,
		locator: "",
		locatorTouched: false,
		locatorInfo: null,
		locatorSeq: 0,
		locatorTimer: 0,
		selectionId: 0,
		selectionKey: "",
		selectionLabel: "",
		existingFilter: "",
		platform: "android",
		platformTouched: false,
		message: "",
		messageTone: "",
		prompt: null,
		busy: false,
		lastOp: null,
		requestSeq: 0
	},
	hasFrame: false,
	frameNote: "",
	frameTone: "",
	visualMode: false,
	visualAuto: false,
	visualRect: null,
	visualLocator: "",
	screenshotBusy: false,
	screenshotTimer: 0,
	screenshotFailures: 0,
	toastTimer: 0,
	hoverFrame: 0,
	drag: null,
	wheelAt: 0,
	statusTimer: 0,
	devices: [],
	ui: {
		panel: "elements",
		detailsTab: "overview",
		paletteOpen: false,
		paletteIndex: 0,
		paletteItems: [],
		paletteReturnFocus: null,
		shortcutsOpen: false,
		shortcutsReturnFocus: null
	}
};
function byId(id) {
	const element = document.getElementById(id);
	if (!element) throw new Error("missing element #" + id);
	return element;
}
function clear(element) {
	if (!element) return;
	while (element.firstChild) element.removeChild(element.firstChild);
}
function authHeaders() {
	return TOKEN ? { Authorization: "Bearer " + TOKEN } : {};
}
var ApiError = class extends Error {
	code;
	details;
	constructor(error) {
		super(error && error.message || "The inspector rejected the request.");
		this.name = "ApiError";
		this.code = error && error.code || "ERROR";
		this.details = error && error.details || null;
	}
};
async function api(path, options) {
	const settings = options || {};
	const headers = Object.assign({}, authHeaders(), settings.headers || {});
	const request = {
		method: settings.method || (settings.body !== void 0 ? "POST" : "GET"),
		headers
	};
	if (settings.body !== void 0) {
		headers["Content-Type"] = "application/json";
		request.body = JSON.stringify(settings.body);
	}
	let response;
	try {
		response = await fetch(path, request);
	} catch (error) {
		throw new ApiError({
			code: "INSPECTOR_UNREACHABLE",
			message: "Cannot reach the inspector: " + error.message
		});
	}
	let payload;
	try {
		payload = await response.json();
	} catch (error) {
		throw new ApiError({
			code: "BAD_RESPONSE",
			message: "The inspector returned a non-JSON response (HTTP " + response.status + ")."
		});
	}
	if (!payload || payload.ok !== true) throw new ApiError(payload && payload.error || {
		code: "HTTP_" + response.status,
		message: "Request failed with HTTP " + response.status + "."
	});
	return payload.data;
}
function toast(message, isError) {
	const element = byId("toast");
	element.textContent = message;
	element.classList.toggle("error", Boolean(isError));
	element.hidden = false;
	clearTimeout(state.toastTimer);
	state.toastTimer = setTimeout(() => {
		element.hidden = true;
	}, isError ? 8e3 : 4e3);
}
function makeButton(label, onClick, className) {
	const button = document.createElement("button");
	button.type = "button";
	button.textContent = label;
	if (className) button.className = className;
	button.addEventListener("click", onClick);
	return button;
}
async function copyText(text, label) {
	const value = String(text === void 0 || text === null ? "" : text);
	if (!value) return;
	try {
		if (navigator.clipboard && navigator.clipboard.writeText) await navigator.clipboard.writeText(value);
		else {
			const area = document.createElement("textarea");
			area.value = value;
			area.setAttribute("readonly", "");
			area.style.position = "fixed";
			area.style.left = "-9999px";
			document.body.appendChild(area);
			area.select();
			document.execCommand("copy");
			document.body.removeChild(area);
		}
		toast((label || "Value") + " copied.");
	} catch (error) {
		toast("Could not copy: " + error.message, true);
	}
}
function setInputStatus(text, isError) {
	const element = byId("input-status");
	element.textContent = text || "";
	element.classList.toggle("error", Boolean(isError));
}
function applyStatus(status) {
	const wasAttached = Boolean(state.status && state.status.attached);
	state.status = status || null;
	if (wasAttached && !(status && status.attached)) clearSnapshot();
	renderStatus();
	if (!wasAttached && status && status.attached) scheduleScreenshot();
}
function degradedEntry(reason) {
	return (state.snapshot && Array.isArray(state.snapshot.degraded) ? state.snapshot.degraded : []).find((entry) => entry && entry.reason === reason) || null;
}
function visualTreeUnavailable() {
	const snapshot = state.snapshot;
	if (!snapshot) return false;
	if (degradedEntry("NOT_INSPECTABLE") || degradedEntry("FLUTTER_SEMANTICS_OFF")) return true;
	return !(Array.isArray(snapshot.nodes) ? snapshot.nodes : []).some((node) => node && (node.visible_fraction || 0) > 0 && !(node.state && node.state.hidden_by_a11y));
}
function syncVisualFallback() {
	if (!state.snapshot) return;
	const unavailable = visualTreeUnavailable();
	if (unavailable && !state.visualAuto && !state.visualMode) {
		state.visualAuto = true;
		setVisualMode(true, { silent: true });
	} else if (!unavailable && state.visualAuto) {
		state.visualAuto = false;
		setVisualMode(false, { silent: true });
	}
}
function setVisualMode(enabled, options) {
	const next = Boolean(enabled);
	const changed = state.visualMode !== next;
	state.visualMode = next;
	if (!next) state.visualRect = null;
	const toggle = byId("region-toggle");
	if (toggle) {
		toggle.classList.toggle("active", next);
		toggle.setAttribute("aria-pressed", next ? "true" : "false");
	}
	const stage = byId("stage");
	if (stage) stage.classList.toggle("region-select", next);
	updateVisualBanner();
	drawOverlay();
	if (changed && !(options && options.silent)) toast(next ? "Region select on: drag on the screenshot to create a fragile region= locator." : "Region select off: dragging on the screenshot scrolls the device again.");
}
function updateVisualBanner() {
	const banner = byId("visual-banner");
	if (!banner) return;
	const unavailable = visualTreeUnavailable();
	const attached = Boolean(state.status && state.status.attached);
	const parts = [];
	if (attached && state.visualMode) parts.push(unavailable ? "Visual fallback: no addressable tree is available. Drag on the screenshot to create a fragile region= locator." : "Region select: drag on the screenshot to create a fragile region= locator. Prefer a tree-based locator when one exists.");
	else if (attached && unavailable) parts.push("No addressable tree is available. Turn on Region and drag on the screenshot to create a fragile region= locator.");
	if (attached && (unavailable || state.visualMode) && state.frameTone) parts.push((state.frameTone === "black" ? "The frame is black" : "The frame is nearly uniform") + ". Protected DRM video, a canvas/game surface, or a screen that is still loading can look like this; region selection still works, and playback/DRM checks belong to TASK-3.");
	if (attached && state.visualLocator) parts.push("Current region: " + state.visualLocator + " (fragile).");
	if (!parts.length) {
		banner.hidden = true;
		banner.textContent = "";
		return;
	}
	banner.hidden = false;
	banner.textContent = parts.join(" ");
}
function frameToneOf(image) {
	try {
		if (!image.naturalWidth || !image.naturalHeight) return "";
		const canvas = document.createElement("canvas");
		canvas.width = 32;
		canvas.height = Math.max(1, Math.round(32 * image.naturalHeight / image.naturalWidth));
		const context = canvas.getContext("2d", { willReadFrequently: true });
		if (!context) return "";
		context.drawImage(image, 0, 0, canvas.width, canvas.height);
		const data = context.getImageData(0, 0, canvas.width, canvas.height).data;
		let min = 255;
		let max = 0;
		let count = 0;
		for (let index = 0; index + 3 < data.length; index += 4) {
			const value = .2126 * data[index] + .7152 * data[index + 1] + .0722 * data[index + 2];
			if (value < min) min = value;
			if (value > max) max = value;
			count += 1;
		}
		if (!count) return "";
		if (max < 24) return "black";
		if (max - min < 6) return "uniform";
		return "";
	} catch (error) {
		return "";
	}
}
function renderStatus() {
	const status = state.status || {};
	const attached = Boolean(status.attached);
	const lease = status.lease || null;
	const readonly = Boolean(lease && lease.mode === "readonly");
	const pill = byId("attach-status");
	pill.textContent = attached ? readonly ? "Attached · read-only" : "Attached" : "Disconnected";
	pill.classList.toggle("on", attached && !readonly);
	pill.classList.toggle("warn", attached && readonly);
	pill.classList.toggle("error", Boolean(attached && status && status.error));
	byId("rev").textContent = status && status.rev ? "rev " + status.rev : "";
	document.body.classList.toggle("is-live", attached && !state.frozen);
	document.body.classList.toggle("is-frozen", attached && Boolean(state.frozen));
	document.body.classList.toggle("is-readonly", readonly);
	document.body.classList.toggle("has-error", Boolean(attached && status && status.error));
	byId("topbar-device").textContent = attached ? status.device || "Device" : "No device";
	byId("topbar-app").textContent = attached ? status.app || "Device surface" : "";
	byId("stage-device-title").textContent = attached ? (status.device || "Device") + " · " + (status.platform || "unknown") : "No device attached";
	byId("stage-app-title").textContent = attached ? status.app || "device surface" : "";
	const screen = state.snapshot && state.snapshot.screen ? state.snapshot.screen : null;
	byId("frame-meta").textContent = screen && screen.logical_w ? Math.round(screen.logical_w) + " × " + Math.round(screen.logical_h || 0) : "";
	let note = state.frozen ? "frozen" : state.eventsOk ? "live · " + state.pollMs + " ms" : "reconnecting…";
	if (state.frameNote) note += " · " + state.frameNote;
	byId("fps").textContent = note;
	renderDeviceCard(attached, status, lease, readonly);
	renderSessionPanel(attached, status, lease, readonly);
	const banner = byId("lease-banner");
	if (readonly) {
		banner.hidden = false;
		banner.textContent = "Read-only: run " + (lease?.owner || "(unknown)") + " owns this device. Inspection continues; input is disabled until it finishes.";
	} else {
		banner.hidden = true;
		banner.textContent = "";
	}
	const flutterBanner = byId("flutter-banner");
	const flutterOff = degradedEntry("FLUTTER_SEMANTICS_OFF");
	if (flutterOff) {
		flutterBanner.hidden = false;
		flutterBanner.textContent = flutterOff.message || "Flutter semantics are off: this app exposes no usable accessibility nodes. Labels, roles and test ids are unavailable until a QA/debug build calls Impresario.ensureSemantics().";
	} else {
		flutterBanner.hidden = true;
		flutterBanner.textContent = "";
	}
	const regionToggle = byId("region-toggle");
	regionToggle.disabled = !attached || !state.snapshot || !state.hasFrame;
	regionToggle.classList.toggle("active", state.visualMode);
	regionToggle.setAttribute("aria-pressed", state.visualMode ? "true" : "false");
	updateVisualBanner();
	const summary = [];
	if (attached) {
		summary.push((status.device || "device") + " · " + (status.platform || "?"));
		if (status.app) summary.push(status.app);
		summary.push((status.nodes || 0) + " nodes");
		summary.push(status.settled ? "settled" : "updating");
		if (readonly) summary.push("read-only");
		if (state.frozen) summary.push("frozen");
		if (state.selectionStale) summary.push("selection stale");
		else if (state.selectionOffscreen) summary.push("selection offscreen");
		if (status.error) summary.push(status.error);
	} else summary.push("No device attached");
	byId("status-text").textContent = summary.join("  ·  ");
	const empty = byId("stage-empty");
	empty.hidden = attached && state.hasFrame;
	empty.textContent = attached ? "Waiting for the first frame…" : "Attach a device to inspect its screen.";
	byId("attach").disabled = attached;
	byId("detach").disabled = !attached;
	byId("freeze").disabled = !attached;
	byId("app-open").disabled = !attached || state.frozen || readonly;
	byId("app-activate").disabled = !attached || state.frozen || readonly;
	byId("app-terminate").disabled = !attached || state.frozen || readonly;
	const backgroundCapable = ![
		"web",
		"webos",
		"tizen"
	].includes(status.platform || "");
	byId("app-background").hidden = !backgroundCapable;
	byId("app-background").disabled = !attached || state.frozen || readonly;
	byId("app-select").disabled = attached ? state.frozen || readonly : false;
	const systemActions = status && status.system_actions || [];
	byId("system-notifications").hidden = !systemActions.includes("notifications");
	byId("system-settings").hidden = !systemActions.includes("settings");
	byId("system-notifications").disabled = !attached || state.frozen || readonly;
	byId("system-settings").disabled = !attached || state.frozen || readonly;
	const enabled = attached && !state.frozen && !readonly;
	for (const id of [
		"tap-selected",
		"scroll-up",
		"scroll-down",
		"scroll-left",
		"scroll-right",
		"send-key",
		"send-type"
	]) byId(id).disabled = !enabled;
	byId("key-select").disabled = !enabled;
	byId("type-text").disabled = !enabled;
	for (const button of document.querySelectorAll(".dpad button[data-key]")) button.disabled = !enabled;
}
function addDefinition(list, label, value, options) {
	if (value === void 0 || value === null || value === "") return;
	const term = document.createElement("dt");
	term.textContent = label;
	const definition = document.createElement("dd");
	definition.textContent = String(value);
	if (options && options.mono) definition.className = "mono";
	list.appendChild(term);
	list.appendChild(definition);
}
function renderDeviceCard(attached, status, lease, readonly) {
	const container = byId("device-meta");
	clear(container);
	if (!attached) {
		container.textContent = "Attach a device to start an inspection session.";
		return;
	}
	const card = document.createElement("div");
	card.className = "device-card";
	const title = document.createElement("div");
	title.className = "device-card-title";
	const name = document.createElement("span");
	name.textContent = status.device || "Device";
	title.appendChild(name);
	const platform = document.createElement("span");
	platform.className = "platform-chip";
	platform.textContent = status.platform || "unknown";
	title.appendChild(platform);
	card.appendChild(title);
	const sub = document.createElement("div");
	sub.className = "device-card-sub";
	sub.textContent = status.app ? "Application · " + status.app : "Device surface";
	card.appendChild(sub);
	const grid = document.createElement("dl");
	grid.className = "device-card-grid";
	addDefinition(grid, "State", status.settled ? "Settled" : "Updating");
	addDefinition(grid, "Nodes", String(status.nodes || 0));
	addDefinition(grid, "Lease", readonly ? "read-only" : "interactive");
	if (lease && lease.owner) addDefinition(grid, "Owner", lease.owner);
	if (status.layer) addDefinition(grid, "Layer", status.layer === "b" ? "Flutter bridge" : "Accessibility");
	if (status.bridge_endpoint) addDefinition(grid, "Bridge", status.bridge_endpoint, { mono: true });
	if (status.error) addDefinition(grid, "Error", status.error);
	card.appendChild(grid);
	container.appendChild(card);
}
function renderSessionPanel(attached, status, lease, readonly) {
	const connection = byId("session-status");
	const acquisition = byId("session-acquisition");
	const capabilities = byId("session-caps");
	const meta = byId("session-meta");
	const raw = byId("session-raw");
	if (!connection || !acquisition || !capabilities || !meta || !raw) return;
	clear(connection);
	clear(acquisition);
	clear(capabilities);
	clear(meta);
	addDefinition(connection, "State", attached ? "Attached" : "Detached");
	if (attached) {
		addDefinition(connection, "Device", status.device || "—", { mono: true });
		addDefinition(connection, "Platform", status.platform || "—");
		addDefinition(connection, "Application", status.app || "device surface");
		addDefinition(connection, "Session", status.session_id || "—", { mono: true });
		addDefinition(connection, "Lease", readonly ? "read-only" : "interactive");
		if (lease && lease.owner) addDefinition(connection, "Lease owner", lease.owner);
		if (status.layer) addDefinition(connection, "Acquisition layer", status.layer === "b" ? "B · Flutter bridge" : "A · accessibility");
		if (status.bridge_endpoint) addDefinition(connection, "Bridge endpoint", status.bridge_endpoint, { mono: true });
		if (status.error) addDefinition(connection, "Error", status.error);
	} else addDefinition(connection, "Device", "No device attached");
	if (attached) {
		addDefinition(acquisition, "Revision", String(status.rev || 0), { mono: true });
		addDefinition(acquisition, "Nodes", String(status.nodes || 0));
		addDefinition(acquisition, "Settled", status.settled ? "yes" : "no");
		addDefinition(acquisition, "Acquisition", (status.acquisition_ms || 0) + " ms");
		addDefinition(acquisition, "Sync", state.frozen ? "frozen" : state.eventsOk ? "live" : "reconnecting");
		if (state.meta && state.meta.poll_interval_ms) addDefinition(acquisition, "Poll interval", state.meta.poll_interval_ms + " ms");
		if (status.truncated) addDefinition(acquisition, "Partial", "node or depth budget reached");
	} else addDefinition(acquisition, "Status", "No active acquisition");
	const capabilitiesList = [];
	if (attached) {
		capabilitiesList.push(["Inspector", "active"]);
		capabilitiesList.push(["Input", readonly ? "read-only" : "interactive"]);
		if (status.layer) capabilitiesList.push(["Layer", status.layer === "b" ? "Flutter bridge" : "Accessibility"]);
		for (const action of status.system_actions || []) capabilitiesList.push(["System", action]);
		if (state.snapshot && state.snapshot.degraded && state.snapshot.degraded.length) capabilitiesList.push(["Degraded", String(state.snapshot.degraded.length)]);
	}
	if (!capabilitiesList.length) {
		const empty = document.createElement("span");
		empty.className = "muted";
		empty.textContent = "Attach a device to inspect capabilities.";
		capabilities.appendChild(empty);
	} else for (const [label, value] of capabilitiesList) {
		const chip = document.createElement("span");
		chip.className = "chip " + (value === "read-only" ? "warn" : "good");
		chip.textContent = label + " · " + value;
		capabilities.appendChild(chip);
	}
	if (state.meta) {
		const metaRows = [];
		const addMeta = (label, value, options) => {
			if (value === void 0 || value === null || value === "") return;
			addDefinition(meta, label, value, options);
			metaRows.push(label);
		};
		addMeta("Workspace", state.meta.workspace, { mono: true });
		addMeta("URL", state.meta.url, { mono: true });
		addMeta("Version", state.meta.version);
		if (state.meta.uptime_ms !== void 0) addMeta("Uptime", formatDuration(state.meta.uptime_ms));
		addMeta("Bind", state.meta.bind, { mono: true });
		addMeta("Token", state.meta.token_required === void 0 ? "" : state.meta.token_required ? "required" : "loopback only");
		if (!metaRows.length) addDefinition(meta, "Workspace", "Not reported by this server");
	} else addDefinition(meta, "Workspace", "Loading…");
	const diagnostic = {
		rev: status && status.rev || 0,
		settled: Boolean(status && status.settled),
		screen: state.snapshot && state.snapshot.screen ? state.snapshot.screen : null,
		node_count: state.snapshot && Array.isArray(state.snapshot.nodes) ? state.snapshot.nodes.length : 0,
		degraded: state.snapshot && state.snapshot.degraded ? state.snapshot.degraded : []
	};
	raw.textContent = JSON.stringify(diagnostic, null, 2);
}
function formatDuration(milliseconds) {
	const seconds = Math.max(0, Math.floor(milliseconds / 1e3));
	if (seconds < 60) return seconds + " s";
	const minutes = Math.floor(seconds / 60);
	if (minutes < 60) return minutes + " min " + seconds % 60 + " s";
	return Math.floor(minutes / 60) + " h " + minutes % 60 + " min";
}
async function refreshStatus() {
	const data = await api("/api/status");
	state.meta = data;
	state.pollMs = data.poll_interval_ms || 250;
	if (!state.freezeInitialized) {
		state.freezeInitialized = true;
		state.frozen = Boolean(data.frozen);
		byId("freeze").checked = state.frozen;
	}
	if (Array.isArray(data.keys) && data.keys.length) populateKeys(data.keys);
	applyStatus(data.status);
}
async function pollStatus() {
	if (document.hidden) return;
	try {
		const data = await api("/api/status");
		state.meta = data;
		state.pollMs = data.poll_interval_ms || state.pollMs;
		applyStatus(data.status);
	} catch (error) {
		state.eventsOk = false;
		renderStatus();
	}
}
async function refreshDevices() {
	const data = await api("/api/devices");
	state.devices = data.devices || [];
	const select = byId("device-select");
	const previous = select.value;
	clear(select);
	for (const device of state.devices) {
		const option = document.createElement("option");
		option.value = device.name;
		option.textContent = device.name + " · " + device.platform + (device.attached ? " · attached" : "");
		select.appendChild(option);
	}
	const wanted = data.attached || previous;
	if (wanted) select.value = wanted;
	if (!select.value && select.options.length > 0) select.selectedIndex = 0;
}
function selectedPlatform() {
	const name = byId("device-select").value;
	const device = (state.devices || []).find((entry) => entry.name === name);
	return device ? device.platform : "";
}
async function refreshSelectedDeviceApps() {
	const platform = selectedPlatform();
	try {
		await refreshApps(platform || void 0);
	} catch (error) {
		toast(error.message, true);
	}
}
async function attachDevice() {
	const name = byId("device-select").value;
	if (!name) {
		toast("Choose a device first.", true);
		return;
	}
	const app = byId("app-select").value || null;
	try {
		const data = await api("/api/attach", { body: {
			device: name,
			app
		} });
		applyStatus(data.status);
		if (data.status && data.status.error) toast(data.status.error, true);
		else toast("Attached to " + name + (app ? " with " + app : "") + ".");
		await Promise.all([
			refreshStatus(),
			refreshDevices(),
			refreshApps()
		]);
		await refreshSnapshot();
		loadScreenshot();
	} catch (error) {
		toast(error.message, true);
	}
}
async function refreshApps(platform) {
	const data = await api("/api/apps" + (platform ? "?platform=" + encodeURIComponent(platform) : ""));
	const select = byId("app-select");
	const previous = select.value || data.current || "";
	clear(select);
	const deviceOnly = document.createElement("option");
	deviceOnly.value = "";
	deviceOnly.textContent = "No app (device only)";
	select.appendChild(deviceOnly);
	for (const app of data.apps || []) {
		const option = document.createElement("option");
		option.value = app.name;
		const platforms = Object.keys(app.ids || {});
		option.textContent = app.name + (platforms.length ? " · " + platforms.join(", ") : "");
		select.appendChild(option);
	}
	const wanted = data.current || previous;
	if (wanted) select.value = wanted;
	if (!select.value) select.value = "";
}
async function switchApp(op) {
	const name = byId("app-select").value;
	if (!name && op === "background") {
		await sendKey("home");
		await refreshSnapshot();
		loadScreenshot();
		return;
	}
	if (!name) {
		toast("Choose an app first.", true);
		return;
	}
	const verbs = {
		launch: "Launched ",
		activate: "Activated ",
		terminate: "Terminated ",
		background: "Sent to the background: "
	};
	try {
		applyStatus((await api("/api/app", { body: {
			app: name,
			op
		} })).status);
		toast(verbs[op] + name + (op === "background" ? " (system surface now)." : "."));
		await Promise.all([refreshStatus(), refreshApps()]);
		await refreshSnapshot();
		loadScreenshot();
	} catch (error) {
		if (error.code === "APP_SWITCH_REQUIRES_ATTACH") {
			const device = state.status && state.status.device;
			if (device) try {
				applyStatus((await api("/api/attach", { body: {
					device,
					app: name
				} })).status);
				toast("Re-attached to " + device + " with " + name + " (this transport binds one app per session).");
				await Promise.all([
					refreshStatus(),
					refreshDevices(),
					refreshApps()
				]);
				await refreshSnapshot();
				loadScreenshot();
				return;
			} catch (attachError) {
				toast(attachError.message, true);
				return;
			}
		}
		toast(error.message, true);
	}
}
async function openSystem(action) {
	try {
		applyStatus((await api("/api/system", { body: { action } })).status);
		toast(action === "notifications" ? "Opened notifications." : "Opened settings.");
		await Promise.all([refreshStatus(), refreshApps()]);
		await new Promise((resolve) => setTimeout(resolve, 400));
		await refreshSnapshot();
		loadScreenshot();
	} catch (error) {
		toast(error.message, true);
	}
}
async function detachDevice() {
	try {
		await api("/api/detach", { body: {} });
		clearSnapshot();
		await Promise.all([refreshStatus(), refreshDevices()]);
		toast("Detached.");
	} catch (error) {
		toast(error.message, true);
	}
}
function clearSnapshot() {
	state.snapshot = null;
	state.nodeIndex = /* @__PURE__ */ new Map();
	state.selectedId = 0;
	state.selectedFingerprint = null;
	state.selectedNode = null;
	state.selectionStale = false;
	state.selectionOffscreen = false;
	state.detailsFor = 0;
	state.detailsKey = "";
	state.detailsSeq += 1;
	state.detailsStale = false;
	state.suggestions = [];
	state.matchIds.clear();
	state.matchSource = "";
	state.locatorFilter = null;
	state.hoverId = 0;
	state.rows = [];
	state.pendingRevealId = 0;
	state.hasFrame = false;
	state.frameNote = "";
	state.frameTone = "";
	state.visualMode = false;
	state.visualAuto = false;
	state.visualRect = null;
	state.visualLocator = "";
	state.screenshotFailures = 0;
	clearTimeout(state.screenshotTimer);
	byId("region-toggle").classList.remove("active");
	byId("region-toggle").setAttribute("aria-pressed", "false");
	byId("stage").classList.remove("region-select");
	byId("screenshot").removeAttribute("src");
	byId("details").textContent = "Select an element in the tree or on the screenshot.";
	byId("details-breadcrumb").textContent = "";
	clearSuggestionsView(byId("suggestions"));
	clearLocatorResult(byId("locator-result"));
	byId("tree-filter").value = "";
	state.filter = "";
	syncTreeFilterClear();
	cancelComposerWork();
	state.composer.selectionId = 0;
	state.composer.selectionKey = "";
	state.composer.selectionLabel = "";
	state.composer.locator = "";
	state.composer.locatorTouched = false;
	state.composer.locatorInfo = null;
	renderTree();
	renderComposer();
	drawOverlay();
	renderStatus();
}
async function toggleFreeze() {
	const frozen = byId("freeze").checked;
	const previous = state.frozen;
	state.frozen = frozen;
	if (frozen) clearTimeout(state.screenshotTimer);
	renderStatus();
	try {
		await api("/api/freeze", { body: { frozen } });
		if (frozen) toast("Frozen. Live updates are paused; the inspector keeps tracking.");
		else {
			await refreshSnapshot();
			loadScreenshot();
			toast("Live updates resumed.");
		}
		renderStatus();
	} catch (error) {
		state.frozen = previous;
		byId("freeze").checked = previous;
		renderStatus();
		toast(error.message, true);
	}
}
function findNode(id) {
	return state.nodeIndex.get(id) || null;
}
function fingerprintOf(node) {
	return {
		role: node.role || "",
		name: node.name || "",
		text: node.text || "",
		test_id: node.test_id || "",
		native_id: node.native_id || ""
	};
}
function nodeKey(node) {
	if (!node) return "";
	const bounds = node.bounds ? [
		Math.round(node.bounds.x),
		Math.round(node.bounds.y),
		Math.round(node.bounds.w),
		Math.round(node.bounds.h)
	].join(",") : "";
	return [
		node.id,
		node.role,
		node.name,
		node.text,
		node.value,
		node.test_id,
		node.native_id,
		bounds,
		node.visible_fraction,
		node.state ? JSON.stringify(node.state) : "",
		node.scroll ? JSON.stringify(node.scroll) : ""
	].join("|");
}
function remapSelection(fingerprint) {
	if (!state.snapshot || !fingerprint) return null;
	const candidates = (state.snapshot.nodes || []).filter((node) => (node.role || "") === fingerprint.role && (node.name || "") === fingerprint.name && (node.test_id || "") === fingerprint.test_id);
	if (candidates.length === 1) return candidates[0];
	const byText = candidates.filter((node) => (node.text || "") === fingerprint.text);
	if (byText.length === 1) return byText[0];
	const byNative = candidates.filter((node) => (node.native_id || "") === fingerprint.native_id);
	return byNative.length === 1 ? byNative[0] : null;
}
function setSnapshot(snapshot) {
	if (!snapshot || !Array.isArray(snapshot.nodes)) return;
	state.snapshot = snapshot;
	state.nodeIndex = new Map(snapshot.nodes.map((node) => [node.id, node]));
	onSnapshot();
}
function onSnapshot() {
	if (!state.snapshot) {
		state.rows = [];
		renderTree();
		drawOverlay();
		renderStatus();
		return;
	}
	syncVisualFallback();
	resolveSelection();
	buildRows();
	renderTree();
	drawOverlay();
	renderStatus();
	if (state.pendingRevealId) {
		const wanted = state.pendingRevealId;
		state.pendingRevealId = 0;
		revealRow(wanted);
	}
	maybeLoadDetails();
	if (state.locatorFilter && state.snapshot && state.locatorFilter.rev !== state.snapshot.rev && state.filter.trim() && looksLikeLocator(state.filter.trim())) runFilter();
	syncComposerSelection();
}
function resolveSelection() {
	if (!state.selectedId && !state.selectedFingerprint) return;
	const current = findNode(state.selectedId);
	if (current) {
		state.selectedNode = current;
		state.selectedFingerprint = fingerprintOf(current);
		state.selectionStale = false;
		state.selectionOffscreen = current.visible_fraction === 0 || Boolean(current.state && current.state.hidden_by_a11y);
		state.detailsStale = false;
		return;
	}
	const remapped = remapSelection(state.selectedFingerprint);
	if (remapped) {
		const previous = state.selectedId;
		state.selectedId = remapped.id;
		state.selectedNode = remapped;
		state.selectedFingerprint = fingerprintOf(remapped);
		state.selectionStale = false;
		state.selectionOffscreen = remapped.visible_fraction === 0;
		state.detailsStale = false;
		if (previous) toast("Selection remapped to e" + remapped.id + ".");
		return;
	}
	state.selectionStale = true;
	state.selectionOffscreen = false;
	if (!state.detailsStale && state.selectedNode) {
		state.detailsStale = true;
		renderDetails(state.selectedNode, { stale: true });
	}
}
function maybeLoadDetails() {
	if (!state.selectedId) return;
	const node = findNode(state.selectedId);
	if (!node) return;
	const key = nodeKey(node);
	if (state.detailsFor === node.id && state.detailsKey === key) return;
	loadDetails(node.id, key);
}
async function refreshSnapshot() {
	try {
		const data = await api("/api/snapshot");
		if (data.status && data.status.status) {
			state.meta = data.status;
			applyStatus(data.status.status);
		}
		setSnapshot(data);
	} catch (error) {
		if (error.code === "NO_SNAPSHOT") {
			state.snapshot = null;
			state.nodeIndex = /* @__PURE__ */ new Map();
			onSnapshot();
			return;
		}
		toast(error.message, true);
	}
}
function buildRows() {
	state.rows = [];
	if (!state.snapshot || !Array.isArray(state.snapshot.nodes)) return;
	const nodes = state.snapshot.nodes;
	let keep = null;
	if (state.locatorFilter) keep = new Set(state.locatorFilter.ids);
	else if (state.filter.trim()) {
		const needle = state.filter.trim().toLowerCase();
		const matching = /* @__PURE__ */ new Set();
		const textOf = (node) => [
			node.role,
			node.name,
			node.text,
			node.value,
			node.test_id,
			node.native_id
		].filter(Boolean).join(" ").toLowerCase();
		for (const node of nodes) if (textOf(node).includes(needle)) matching.add(node.id);
		keep = matching;
	}
	const byParent = /* @__PURE__ */ new Map();
	for (const node of nodes) {
		const parent = node.parent_id || 0;
		if (!byParent.has(parent)) byParent.set(parent, []);
		byParent.get(parent).push(node);
	}
	const rows = [];
	const seen = /* @__PURE__ */ new Set();
	const walk = (node, depth) => {
		if (seen.has(node.id)) return;
		seen.add(node.id);
		const children = byParent.get(node.id) || [];
		const expanded = Boolean(keep) || !state.collapsed.has(node.id);
		rows.push({
			node,
			depth,
			hasChildren: children.length > 0,
			expanded
		});
		if (expanded) for (const child of children) walk(child, depth + 1);
	};
	for (const root of byParent.get(0) || []) walk(root, 0);
	for (const node of nodes) if (!seen.has(node.id)) rows.push({
		node,
		depth: 0,
		hasChildren: false,
		expanded: false
	});
	if (!keep) {
		state.rows = rows;
		return;
	}
	const index = new Map(nodes.map((node) => [node.id, node]));
	const visible = new Set(keep);
	for (const id of keep) {
		let current = index.get(id);
		let guard = 0;
		while (current && guard < 400) {
			visible.add(current.id);
			current = index.get(current.parent_id || 0);
			guard += 1;
		}
	}
	state.rows = rows.filter((row) => visible.has(row.node.id));
}
function renderTree() {
	const tree = byId("tree");
	if (!state.rows.length) {
		tree.dataset.ready = "";
		let emptyMessage = "No accessible elements in the current view.";
		if (state.locatorFilter) emptyMessage = "No nodes match this locator.";
		else if (state.filter.trim()) emptyMessage = "No elements match this search.";
		renderTreeView(tree, {
			rows: state.rows,
			start: 0,
			end: 0,
			totalHeight: 0,
			offsetY: 0,
			selectedId: state.selectedId,
			hoverId: state.hoverId,
			matchIds: state.matchIds,
			emptyMessage,
			onToggle: toggleCollapsed,
			onSelect: (id) => selectNode(id),
			onHover: setHover
		});
		updateTreeCount();
		return;
	}
	tree.dataset.ready = "1";
	const height = tree.clientHeight || 320;
	const start = Math.max(0, Math.floor(tree.scrollTop / ROW_HEIGHT) - 8);
	const end = Math.min(state.rows.length, Math.ceil((tree.scrollTop + height) / ROW_HEIGHT) + 8);
	renderTreeView(tree, {
		rows: state.rows,
		start,
		end,
		totalHeight: state.rows.length * ROW_HEIGHT,
		offsetY: start * ROW_HEIGHT,
		selectedId: state.selectedId,
		hoverId: state.hoverId,
		matchIds: state.matchIds,
		emptyMessage: "",
		onToggle: toggleCollapsed,
		onSelect: (id) => selectNode(id),
		onHover: setHover
	});
	updateTreeCount();
}
function updateTreeCount() {
	const element = byId("tree-count");
	if (!element) return;
	element.classList.remove("error");
	const total = state.snapshot && Array.isArray(state.snapshot.nodes) ? state.snapshot.nodes.length : 0;
	if (state.locatorFilter) {
		element.textContent = state.locatorFilter.count + " match" + (state.locatorFilter.count === 1 ? "" : "es") + " · " + total + " nodes";
		element.classList.add("ok");
	} else if (state.filter.trim()) {
		element.textContent = state.rows.length + " shown · " + total + " nodes";
		element.classList.remove("ok");
	} else {
		element.textContent = total + " nodes";
		element.classList.remove("ok");
	}
}
function updateTreeClasses() {
	renderTree();
}
function toggleCollapsed(id) {
	if (state.collapsed.has(id)) state.collapsed.delete(id);
	else state.collapsed.add(id);
	buildRows();
	renderTree();
}
function expandAll() {
	state.collapsed.clear();
	buildRows();
	renderTree();
}
function collapseAll() {
	if (!state.snapshot) return;
	for (const node of state.snapshot.nodes || []) state.collapsed.add(node.id);
	buildRows();
	renderTree();
}
function setHover(id) {
	if (state.hoverId === id) return;
	state.hoverId = id;
	updateTreeClasses();
	drawOverlay();
}
function selectNode(id, options) {
	const node = findNode(id);
	if (!node) return;
	const changed = state.selectedId !== id;
	state.selectedId = id;
	state.selectedNode = node;
	state.selectedFingerprint = fingerprintOf(node);
	state.selectionStale = false;
	state.selectionOffscreen = node.visible_fraction === 0 || Boolean(node.state && node.state.hidden_by_a11y);
	state.detailsStale = false;
	if (changed) {
		state.detailsFor = 0;
		state.detailsKey = "";
		state.suggestions = [];
		clearSuggestionsView(byId("suggestions"));
		byId("details").textContent = "Loading…";
	}
	if (options && options.reveal) revealRow(id);
	else updateTreeClasses();
	drawOverlay();
	renderStatus();
	maybeLoadDetails();
	syncComposerSelection();
}
function revealRow(id) {
	const index = state.rows.findIndex((row) => row.node.id === id);
	if (index < 0) return;
	const tree = byId("tree");
	const top = index * ROW_HEIGHT;
	const height = tree.clientHeight || 320;
	if (top < tree.scrollTop) tree.scrollTop = top;
	else if (top + ROW_HEIGHT > tree.scrollTop + height) tree.scrollTop = top + ROW_HEIGHT - height;
	renderTree();
}
function moveSelection(delta) {
	if (!state.rows.length) return;
	const index = state.rows.findIndex((row) => row.node.id === state.selectedId);
	const next = index < 0 ? 0 : Math.max(0, Math.min(state.rows.length - 1, index + delta));
	const row = state.rows[next];
	if (row) {
		selectNode(row.node.id, { reveal: true });
		focusTreeRow(row.node.id);
	}
}
function focusTreeRow(id) {
	if (!id) return;
	const element = document.querySelector("#tree .tree-row[data-id=\"" + id + "\"]");
	if (element) element.focus({ preventScroll: true });
}
async function loadDetails(id, key) {
	const seq = state.detailsSeq + 1;
	state.detailsSeq = seq;
	state.detailsFor = id;
	state.detailsKey = key;
	try {
		const node = await api("/api/node?id=" + id);
		const suggestions = await api("/api/node/suggest?id=" + id).catch(() => null);
		if (seq !== state.detailsSeq || state.selectedId !== id) return;
		state.selectedNode = node;
		if (!findNode(id)) {
			state.selectionStale = true;
			state.detailsStale = true;
			renderDetails(node, { stale: true });
			return;
		}
		if (suggestions) state.suggestions = suggestions.suggestions || [];
		state.detailsStale = false;
		renderDetails(node, { stale: false });
		if (suggestions) {
			renderSuggestions(suggestions);
			applyComposerSuggestions(state.suggestions);
		}
	} catch (error) {
		if (seq !== state.detailsSeq || state.selectedId !== id) return;
		state.detailsFor = 0;
		state.detailsKey = "";
		if (state.selectedNode) renderDetails(state.selectedNode, {
			stale: true,
			error: error.message
		});
	}
}
function renderDetails(node, options) {
	const details = byId("details");
	const breadcrumb = byId("details-breadcrumb");
	clear(details);
	if (breadcrumb) breadcrumb.textContent = "";
	if (!node) {
		details.textContent = "Select an element in the tree or on the screenshot.";
		return;
	}
	const settings = options || {};
	if (breadcrumb) breadcrumb.textContent = breadcrumbOf(node);
	if (settings.stale) {
		const banner = document.createElement("div");
		banner.className = "banner warn";
		banner.textContent = state.selectionOffscreen ? "The selected node is outside the viewport. Showing the last known state." : "The selected node is no longer in the current snapshot. Showing the last known state.";
		details.appendChild(banner);
		const actions = document.createElement("div");
		actions.className = "button-row";
		if (state.selectionOffscreen || node.bounds) actions.appendChild(makeButton("Scroll to reveal", scrollToReveal, "button button-secondary"));
		actions.appendChild(makeButton("Refresh snapshot", refreshSnapshot, "button button-secondary"));
		details.appendChild(actions);
		if (settings.error) {
			const error = document.createElement("div");
			error.className = "meta error";
			error.textContent = settings.error;
			details.appendChild(error);
		}
	}
	const header = document.createElement("div");
	header.className = "details-header";
	const glyph = document.createElement("div");
	glyph.className = "details-glyph";
	glyph.textContent = (node.role || "node").slice(0, 2).toUpperCase();
	header.appendChild(glyph);
	const title = document.createElement("div");
	title.className = "details-title";
	const role = document.createElement("div");
	role.className = "details-role";
	role.textContent = node.role || "generic";
	title.appendChild(role);
	const name = document.createElement("div");
	name.className = "details-name";
	name.textContent = node.name || node.text || node.value || node.test_id || "Unnamed element";
	title.appendChild(name);
	const ref = document.createElement("div");
	ref.className = "details-ref";
	ref.textContent = node.ref || "e" + node.id;
	title.appendChild(ref);
	header.appendChild(title);
	details.appendChild(header);
	const badges = document.createElement("div");
	badges.className = "details-badges";
	const addBadge = (text, tone) => {
		if (!text) return;
		const badge = document.createElement("span");
		badge.className = "badge" + (tone ? " " + tone : "");
		badge.textContent = text;
		badges.appendChild(badge);
	};
	if (node.visible_fraction === 0) addBadge("offscreen", "warn");
	if (node.state && node.state.focused) addBadge("focused", "good");
	if (node.state && node.state.selected) addBadge("selected", "good");
	if (node.state && node.state.checked === true) addBadge("checked");
	if (node.state && node.state.disabled) addBadge("disabled", "warn");
	if (node.secure) addBadge("secure value", "warn");
	if (node.children_hidden_count) addBadge("+" + node.children_hidden_count + " hidden");
	if (node.test_id) addBadge("testid");
	if (node.widget_type) addBadge("Flutter widget");
	if (badges.children.length) details.appendChild(badges);
	const tabs = document.createElement("div");
	tabs.className = "details-tabs";
	const tabDefinitions = [
		["overview", "Overview"],
		["attributes", "Attributes"],
		["raw", "Raw"]
	];
	let activeTab = state.ui.detailsTab || "overview";
	if (activeTab === "raw" && !node.raw) activeTab = "overview";
	const content = document.createElement("div");
	content.className = "details-content";
	for (const [key, label] of tabDefinitions) {
		const tab = document.createElement("button");
		tab.type = "button";
		tab.className = "details-tab" + (key === activeTab ? " is-active" : "");
		tab.textContent = label;
		tab.setAttribute("aria-pressed", key === activeTab ? "true" : "false");
		tab.addEventListener("click", () => {
			state.ui.detailsTab = key;
			try {
				localStorage.setItem(DETAILS_TAB_KEY, key);
			} catch (error) {}
			renderDetails(state.selectedNode || node, { stale: state.detailsStale });
		});
		tabs.appendChild(tab);
	}
	details.appendChild(tabs);
	const bounds = node.bounds ? Math.round(node.bounds.x) + ", " + Math.round(node.bounds.y) + "  ·  " + Math.round(node.bounds.w) + " × " + Math.round(node.bounds.h) : "";
	const visible = node.visible_fraction === void 0 ? "" : Math.round(node.visible_fraction * 100) + "%";
	if (activeTab === "raw") {
		const pre = document.createElement("pre");
		pre.textContent = JSON.stringify(node.raw || {}, null, 2);
		content.appendChild(pre);
	} else {
		const list = document.createElement("dl");
		const fields = activeTab === "overview" ? [
			["Role", node.role],
			["Name", node.name],
			["Text", node.text],
			["Value", node.secure ? "***" : node.value],
			["Test id", node.test_id],
			["Native id", node.native_id],
			["Bounds", bounds],
			["Visible", visible],
			["State", stateSummary(node.state)],
			["Scroll", scrollSummary(node.scroll)],
			["Widget", node.widget_type],
			["Source", node.source_location],
			["Children", node.children === void 0 ? "" : String(node.children)]
		] : [
			["Ref", node.ref || "e" + node.id],
			["Role", node.role],
			["Name", node.name],
			["Text", node.text],
			["Value", node.secure ? "***" : node.value],
			["Test id", node.test_id],
			["Native id", node.native_id],
			["Widget", node.widget_type],
			["Widget key", node.widget_key],
			["Source", node.source_location],
			["Bounds", bounds],
			["Visible", visible],
			["State", stateSummary(node.state)],
			["Scroll", scrollSummary(node.scroll)],
			["CSS", node.css_selector],
			["XPath", node.xpath],
			["Children", node.children === void 0 ? "" : String(node.children)],
			["Hidden children", node.children_hidden_count ? String(node.children_hidden_count) : ""],
			["Secure", node.secure ? "yes · value masked" : ""]
		];
		for (const [label, value] of fields) {
			if (value === void 0 || value === null || value === "") continue;
			const term = document.createElement("dt");
			term.textContent = label;
			const definition = document.createElement("dd");
			definition.textContent = String(value);
			if ([
				"Ref",
				"Native id",
				"Test id",
				"Widget key",
				"Source",
				"CSS",
				"XPath",
				"Bounds"
			].includes(label)) definition.className = "mono";
			list.appendChild(term);
			list.appendChild(definition);
		}
		content.appendChild(list);
	}
	details.appendChild(content);
	const actions = document.createElement("div");
	actions.className = "details-actions";
	actions.appendChild(makeButton("Add to scene", focusComposer, "button button-primary small"));
	const best = state.suggestions.length ? state.suggestions[0].locator : "";
	actions.appendChild(makeButton("Copy locator", () => copyText(best, "Locator"), "button button-secondary small"));
	actions.appendChild(makeButton("Copy ref", () => copyText(node.ref || "e" + node.id, "Ref"), "button button-secondary small"));
	actions.appendChild(makeButton("Copy JSON", () => copyText(JSON.stringify(node, null, 2), "Node JSON"), "button button-secondary small"));
	details.appendChild(actions);
}
function breadcrumbOf(node) {
	const parts = [];
	let current = node;
	let guard = 0;
	while (current && guard < 8) {
		const name = current.name || current.text;
		const label = (current.role || "node") + (name ? " \"" + name.slice(0, 24) + "\"" : "");
		parts.unshift(label);
		current = current.parent_id ? state.nodeIndex.get(current.parent_id) : null;
		guard += 1;
	}
	return parts.join(" › ");
}
function stateSummary(nodeState) {
	if (!nodeState) return "";
	return [
		"focused",
		"selected",
		"checked",
		"expanded",
		"pressed",
		"disabled",
		"readonly",
		"required",
		"hidden_by_a11y"
	].filter((name) => nodeState[name] === true).join(", ");
}
function scrollSummary(scroll) {
	if (!scroll) return "";
	const parts = [];
	if (scroll.axis) parts.push(scroll.axis);
	if (scroll.can_scroll_forward) parts.push("more forward");
	if (scroll.can_scroll_backward) parts.push("more backward");
	return parts.join(", ");
}
async function scrollToReveal() {
	const node = state.selectedNode;
	const screen = state.snapshot && state.snapshot.screen ? state.snapshot.screen : {};
	let direction = "down";
	if (node && node.bounds && screen.logical_h) {
		if (node.bounds.y + node.bounds.h <= 0) direction = "up";
		else if (node.bounds.y >= screen.logical_h) direction = "down";
		else direction = node.bounds.y < screen.logical_h / 2 ? "up" : "down";
	}
	await sendScroll(direction, 3);
	await refreshSnapshot();
}
function renderSuggestions(data) {
	renderSuggestionsView(byId("suggestions"), {
		suggestions: data && data.suggestions || [],
		selectedId: state.selectedId,
		onPick: (suggestion) => {
			byId("locator-input").value = suggestion.locator;
			setComposerLocator(suggestion.locator, true);
			resolveLocator(suggestion.locator, { reveal: true });
		},
		onCopy: (suggestion) => {
			copyText(suggestion.locator, "Locator");
		}
	});
}
function drawOverlay() {
	const image = byId("screenshot");
	const canvas = byId("overlay");
	const snapshot = state.snapshot;
	if (!snapshot || !image.complete || !image.naturalWidth) {
		canvas.width = 1;
		canvas.height = 1;
		return;
	}
	const rect = image.getBoundingClientRect();
	if (rect.width < 1 || rect.height < 1) return;
	const ratio = window.devicePixelRatio || 1;
	canvas.width = Math.max(1, Math.round(rect.width * ratio));
	canvas.height = Math.max(1, Math.round(rect.height * ratio));
	canvas.style.width = rect.width + "px";
	canvas.style.height = rect.height + "px";
	const context = canvas.getContext("2d");
	if (!context) return;
	context.setTransform(ratio, 0, 0, ratio, 0, 0);
	context.clearRect(0, 0, rect.width, rect.height);
	const screen = snapshot.screen || {};
	const scaleX = rect.width / (screen.logical_w || 1);
	const scaleY = rect.height / (screen.logical_h || 1);
	const drawNode = (node, color, width, dashed) => {
		if (!node || !node.bounds) return;
		const bounds = node.bounds;
		context.save();
		context.strokeStyle = color;
		context.lineWidth = width;
		if (dashed) context.setLineDash([4, 3]);
		context.strokeRect(bounds.x * scaleX, bounds.y * scaleY, Math.max(1, bounds.w * scaleX), Math.max(1, bounds.h * scaleY));
		context.restore();
	};
	if (!Array.isArray(snapshot.nodes)) return;
	for (const node of snapshot.nodes) if (state.matchIds.has(node.id)) drawNode(node, "#f2c14e", 1.5);
	for (const node of snapshot.nodes) {
		if (node.state && node.state.focused) drawNode(node, "#c792ea", 1.5);
		if (node.scroll) {
			drawNode(node, "#8d9ab0", 1, true);
			drawScrollBadge(context, node, scaleX, scaleY);
		}
	}
	const hover = findNode(state.hoverId);
	if (hover) drawNode(hover, "#5cc8ff", 1.5);
	const selected = findNode(state.selectedId);
	if (selected) {
		drawNode(selected, "#57d38c", 2.5);
		if (selected.bounds) {
			const label = (selected.role || "generic") + " " + (selected.name || selected.text || "").slice(0, 48);
			context.font = "11px \"Segoe UI\", system-ui, sans-serif";
			const metrics = context.measureText(label);
			const x = Math.max(0, selected.bounds.x * scaleX);
			const y = Math.max(14, selected.bounds.y * scaleY - 4);
			context.fillStyle = "rgba(10, 14, 20, 0.85)";
			context.fillRect(x, y - 13, metrics.width + 8, 16);
			context.fillStyle = "#57d38c";
			context.fillText(label, x + 4, y - 1);
		}
	}
	const visual = state.visualRect;
	if (visual) {
		const left = Math.min(visual.start.x, visual.last.x) * scaleX;
		const top = Math.min(visual.start.y, visual.last.y) * scaleY;
		const width = Math.abs(visual.last.x - visual.start.x) * scaleX;
		const height = Math.abs(visual.last.y - visual.start.y) * scaleY;
		context.save();
		context.fillStyle = "rgba(242, 193, 78, 0.14)";
		context.fillRect(left, top, Math.max(1, width), Math.max(1, height));
		context.strokeStyle = "#f2c14e";
		context.lineWidth = 1.5;
		context.setLineDash([6, 4]);
		context.strokeRect(left, top, Math.max(1, width), Math.max(1, height));
		context.restore();
	}
}
function drawScrollBadge(context, node, scaleX, scaleY) {
	if (!node.bounds) return;
	const x = Math.max(0, node.bounds.x * scaleX + 2);
	const y = Math.max(10, node.bounds.y * scaleY + 10);
	context.save();
	context.font = "10px \"Segoe UI\", system-ui, sans-serif";
	context.fillStyle = "rgba(10, 14, 20, 0.75)";
	context.fillRect(x - 2, y - 9, 38, 12);
	context.fillStyle = "#8d9ab0";
	context.fillText(node.scroll && node.scroll.axis === "horizontal" ? "↔ scroll" : "↕ scroll", x, y);
	context.restore();
}
function stagePoint(event) {
	const rect = byId("screenshot").getBoundingClientRect();
	if (rect.width < 1 || rect.height < 1 || !state.snapshot) return null;
	const screen = state.snapshot.screen || {};
	return {
		x: (event.clientX - rect.left) / rect.width * (screen.logical_w || 1),
		y: (event.clientY - rect.top) / rect.height * (screen.logical_h || 1)
	};
}
function contains(bounds, x, y) {
	if (!bounds) return false;
	return x >= bounds.x && y >= bounds.y && x <= bounds.x + bounds.w && y <= bounds.y + bounds.h;
}
function area(node) {
	return node.bounds ? Math.max(1, node.bounds.w * node.bounds.h) : Number.MAX_VALUE;
}
function nodesAt(point) {
	if (!state.snapshot || !Array.isArray(state.snapshot.nodes)) return [];
	return state.snapshot.nodes.filter((node) => (node.visible_fraction || 0) > 0 && contains(node.bounds, point.x, point.y)).sort((left, right) => area(left) - area(right));
}
function stagePointerDown(event) {
	if (event.button !== void 0 && event.button !== 0) return;
	const point = stagePoint(event);
	if (!point) return;
	state.drag = {
		start: point,
		last: point,
		startX: event.clientX,
		startY: event.clientY,
		pointerId: event.pointerId,
		moved: false,
		visual: state.visualMode
	};
	if (state.visualMode) {
		state.visualRect = {
			start: point,
			last: point
		};
		drawOverlay();
	}
	const stage = byId("stage");
	if (stage.setPointerCapture) try {
		stage.setPointerCapture(event.pointerId);
	} catch (error) {}
	stage.classList.add("dragging");
}
function stagePointerMove(event) {
	const drag = state.drag;
	if (drag && drag.pointerId === event.pointerId) {
		const point = stagePoint(event);
		if (point) {
			drag.last = point;
			if (drag.visual) {
				state.visualRect = {
					start: drag.start,
					last: point
				};
				drawOverlay();
				return;
			}
			if (Math.abs(event.clientX - drag.startX) + Math.abs(event.clientY - drag.startY) > 10) drag.moved = true;
		}
		return;
	}
	if (state.hoverFrame) return;
	state.hoverFrame = window.requestAnimationFrame(() => {
		state.hoverFrame = 0;
		const point = stagePoint(event);
		if (!point) return;
		const candidates = nodesAt(point);
		setHover(candidates.length ? candidates[0].id : 0);
	});
}
async function stagePointerUp(event) {
	const drag = state.drag;
	if (!drag || drag.pointerId !== event.pointerId) return;
	state.drag = null;
	byId("stage").classList.remove("dragging");
	const point = stagePoint(event) || drag.last || drag.start;
	if (drag.visual) {
		state.visualRect = {
			start: drag.start,
			last: point
		};
		await createVisualRegion(drag.start, point);
		return;
	}
	if (drag.moved) {
		await sendSwipe(drag.start.x, drag.start.y, drag.last.x, drag.last.y, 0);
		return;
	}
	const candidates = nodesAt(point);
	if (!candidates.length) {
		if (state.snapshot && Array.isArray(state.snapshot.nodes) && state.snapshot.nodes.length > 0 && state.hasFrame) {
			setVisualMode(true, { silent: true });
			toast("No accessibility node at that point. Region select is on; drag to select the visual element.");
		}
		return;
	}
	let node = candidates[0];
	if (event.altKey || event.metaKey) node = candidates[(candidates.findIndex((candidate) => candidate.id === state.selectedId) + 1) % candidates.length];
	selectNode(node.id);
}
async function createVisualRegion(start, end) {
	const x = Math.min(start.x, end.x);
	const y = Math.min(start.y, end.y);
	const w = Math.abs(end.x - start.x);
	const h = Math.abs(end.y - start.y);
	if (w < 3 || h < 3) {
		state.visualRect = null;
		drawOverlay();
		toast("Drag a larger region on the screenshot.", true);
		return;
	}
	try {
		const data = await api("/api/visual/region", { body: {
			x,
			y,
			w,
			h
		} });
		state.visualLocator = data.locator;
		byId("locator-input").value = data.locator;
		const result = byId("locator-result");
		const parts = [
			"Visual region",
			data.locator,
			"fragile"
		];
		if (data.clamped) parts.push("clamped to screen");
		if (data.tree_available) parts.push("a tree-based locator exists; prefer it");
		else parts.push("no addressable tree");
		if (typeof data.matches === "number") parts.push(data.matches === 1 ? "overlaps 1 node" : data.matches === 0 ? "no current node overlaps" : "overlaps " + data.matches + " nodes");
		renderLocatorMessage(result, "warn", parts.join(" · "));
		updateVisualBanner();
		drawOverlay();
		toast("Region locator " + data.locator + " selected (fragile).");
	} catch (error) {
		state.visualRect = null;
		drawOverlay();
		toast(error.message, true);
	}
}
function stageWheel(event) {
	if (!state.status || !state.status.attached || state.frozen) return;
	if (state.status.lease && state.status.lease.mode === "readonly") return;
	event.preventDefault();
	const now = Date.now();
	if (now - state.wheelAt < 120) return;
	state.wheelAt = now;
	sendScroll(Math.abs(event.deltaY) >= Math.abs(event.deltaX) ? event.deltaY > 0 ? "down" : "up" : event.deltaX > 0 ? "right" : "left", 1);
}
function populateKeys(keys) {
	const select = byId("key-select");
	const previous = select.value;
	clear(select);
	for (const key of keys) {
		const option = document.createElement("option");
		option.value = key;
		option.textContent = key;
		select.appendChild(option);
	}
	if (previous && keys.includes(previous)) select.value = previous;
	if (!select.value && select.options.length > 0) select.value = "ok";
}
async function sendInput(body, label) {
	if (!state.status || !state.status.attached) {
		toast("Attach a device first.", true);
		return null;
	}
	if (state.frozen) {
		toast("Unfreeze to interact with the device.", true);
		return null;
	}
	if (state.status.lease && state.status.lease.mode === "readonly") {
		toast("Read-only while a run owns the device; input will resume when it finishes.", true);
		return null;
	}
	try {
		const data = await api("/api/input", { body });
		setInputStatus((label || body.kind) + " · rev " + data.rev);
		if (data.status) applyStatus(data.status);
		await refreshSnapshot();
		loadScreenshot();
		return data;
	} catch (error) {
		setInputStatus((label || body.kind) + " failed", true);
		toast(error.message, true);
		return null;
	}
}
function selectionRef() {
	if (!state.selectedId || state.selectionStale) return 0;
	return state.selectedId;
}
async function tapSelected() {
	if (!state.selectedId) {
		toast("Select an element in the tree or on the screenshot first.", true);
		return;
	}
	if (state.selectionStale) {
		toast("The selected node is stale; refresh the snapshot first.", true);
		return;
	}
	if (state.selectionOffscreen) {
		toast("The selected node is outside the viewport; scroll to reveal it first.", true);
		return;
	}
	await sendInput({
		kind: "tap",
		ref: "e" + state.selectedId
	}, "tap");
}
async function sendScroll(direction, count) {
	const body = {
		kind: "scroll",
		direction,
		count: count || 1
	};
	const ref = selectionRef();
	if (ref) body.ref = "e" + ref;
	await sendInput(body, "scroll " + direction);
}
async function sendKey(name) {
	await sendInput({
		kind: "key",
		key: name
	}, "key " + name);
}
async function sendType() {
	const input = byId("type-text");
	const text = input.value;
	if (!text) {
		toast("Enter text to type.", true);
		return;
	}
	const body = {
		kind: "type",
		text
	};
	const ref = selectionRef();
	if (ref) body.ref = "e" + ref;
	if (await sendInput(body, "type")) input.value = "";
}
async function sendSwipe(x1, y1, x2, y2, durationMs) {
	await sendInput({
		kind: "swipe",
		x: x1,
		y: y1,
		end_x: x2,
		end_y: y2,
		duration_ms: durationMs || 0
	}, "swipe");
}
function parseRef(value) {
	if (typeof value === "number") return value;
	const text = String(value || "").trim();
	const digits = text.startsWith("e") ? text.slice(1) : text;
	const id = Number(digits);
	return Number.isFinite(id) ? id : 0;
}
function looksLikeLocator(value) {
	const text = String(value || "").trim();
	if (!text) return false;
	if (text === "focused") return true;
	if (text.includes(">>") || text.includes("within(")) return true;
	return /(^|\s)(role|text|name|testid|id|css|xpath|region|state|index|nth|level|value)\s*=/i.test(text);
}
function applyMatches(data) {
	state.matchIds = new Set((data.matches || []).map((match) => parseRef(match.id)));
	state.matchSource = "panel";
}
async function resolveLocator(locator, options) {
	const settings = options || {};
	const value = (locator === void 0 ? byId("locator-input").value : locator).trim();
	if (!value) {
		toast("Enter a locator first.", true);
		return null;
	}
	try {
		const data = await api("/api/locator/resolve", { body: { locator: value } });
		applyMatches(data);
		renderLocatorResult(data);
		if (settings.reveal && data.unique && data.matches && data.matches.length === 1) selectNode(parseRef(data.matches[0].id), { reveal: true });
		renderTree();
		drawOverlay();
		return data;
	} catch (error) {
		state.matchIds.clear();
		renderTree();
		drawOverlay();
		renderLocatorMessage(byId("locator-result"), "error", error.message);
		if (!settings.quiet) toast(error.message, true);
		return null;
	}
}
async function verifyLocator() {
	const value = byId("locator-input").value.trim();
	if (!value) {
		toast("Enter a locator first.", true);
		return;
	}
	try {
		const data = await api("/api/locator/verify", { body: { locator: value } });
		applyMatches(data);
		renderTree();
		drawOverlay();
		renderVerifyResult(data);
	} catch (error) {
		renderLocatorMessage(byId("locator-result"), "error", error.message);
	}
}
function renderLocatorResult(data) {
	const result = byId("locator-result");
	const count = data.count || 0;
	result.className = "result " + (data.unique ? "ok" : count ? "warn" : "error");
	renderLocatorResultView(result, {
		summary: [[count + (count === 1 ? " match" : " matches"), count ? "" : "warn"], [data.unique ? "unique" : "not unique", data.unique ? "good" : "warn"]],
		matches: data.matches,
		onSelectMatch: (match) => selectNode(parseRef(match.id), { reveal: true })
	});
}
function renderVerifyResult(data) {
	const result = byId("locator-result");
	result.className = "result " + (data.stable ? "ok" : data.count ? "warn" : "error");
	renderLocatorResultView(result, {
		summary: [
			["count " + data.count, ""],
			[data.unique ? "unique" : "not unique", data.unique ? "good" : "warn"],
			[data.visible ? "visible" : "hidden", data.visible ? "good" : "warn"],
			[data.stable ? "stable" : "unstable", data.stable ? "good" : "warn"]
		],
		matches: data.matches,
		onSelectMatch: (match) => selectNode(parseRef(match.id), { reveal: true })
	});
}
function onFilterInput(event) {
	state.filter = event.target.value;
	syncTreeFilterClear();
	clearTimeout(state.filterTimer);
	state.filterTimer = setTimeout(runFilter, FILTER_DEBOUNCE_MS);
}
function syncTreeFilterClear() {
	const button = byId("tree-filter-clear");
	if (button) button.hidden = !byId("tree-filter").value;
}
function clearTreeFilter() {
	byId("tree-filter").value = "";
	state.filter = "";
	state.locatorFilter = null;
	if (state.matchSource === "tree") {
		state.matchIds.clear();
		state.matchSource = "";
	}
	syncTreeFilterClear();
	buildRows();
	renderTree();
	drawOverlay();
}
async function runFilter() {
	const value = state.filter.trim();
	const seq = state.filterSeq + 1;
	state.filterSeq = seq;
	if (!looksLikeLocator(value)) {
		state.locatorFilter = null;
		if (state.matchSource === "tree") {
			state.matchIds.clear();
			state.matchSource = "";
			drawOverlay();
		}
		buildRows();
		renderTree();
		return;
	}
	try {
		const data = await api("/api/locator/resolve", { body: { locator: value } });
		if (seq !== state.filterSeq) return;
		const filter = {
			ids: new Set((data.matches || []).map((match) => parseRef(match.id))),
			count: data.count || 0,
			rev: data.rev
		};
		state.locatorFilter = filter;
		state.matchIds = new Set(filter.ids);
		state.matchSource = "tree";
		buildRows();
		renderTree();
		drawOverlay();
	} catch (error) {
		if (seq !== state.filterSeq) return;
		state.locatorFilter = null;
		if (state.matchSource === "tree") {
			state.matchIds.clear();
			state.matchSource = "";
		}
		buildRows();
		renderTree();
		drawOverlay();
		const count = byId("tree-count");
		count.textContent = "invalid locator: " + error.message;
		count.classList.add("error");
	}
}
function clearMatches() {
	state.matchIds.clear();
	state.matchSource = "";
	state.locatorFilter = null;
	clearLocatorResult(byId("locator-result"));
	byId("tree-filter").value = "";
	state.filter = "";
	syncTreeFilterClear();
	buildRows();
	renderTree();
	drawOverlay();
}
var SCENE_PLATFORMS = [
	"android",
	"androidtv",
	"ios",
	"tvos",
	"tizen",
	"webos",
	"web"
];
function platformKey(value) {
	const key = String(value || "").toLowerCase();
	if (key === "tizenos") return "tizen";
	return key;
}
function platformOfSelection() {
	return state.status && state.status.platform || void 0;
}
function sceneDocument() {
	return state.edit || state.scene;
}
function sceneColumns() {
	return (state.scene && state.scene.columns || []).filter((column) => Boolean(column.platform));
}
function scenePieces() {
	const pieces = state.scene && state.scene.scene && state.scene.scene.pieces;
	return Array.isArray(pieces) ? pieces : [];
}
function findSceneColumn(name) {
	return sceneColumns().find((column) => column.name === name) || null;
}
function findScenePiece(name) {
	return scenePieces().find((piece) => piece.name === name) || null;
}
function selectorFor(piece, platform) {
	if (!piece || !platform) return "";
	const key = platformKey(platform);
	const selector = (piece.selectors || []).find((candidate) => platformKey(candidate.key) === key);
	return selector ? selector.raw : "";
}
function nodeSeedName(node) {
	const seed = node && (node.name || node.text || node.test_id || node.role) || "Element";
	return String(seed).replace(/[^A-Za-z0-9 _.-]/g, "").trim() || "Element";
}
function nodeSelectionLabel(node) {
	if (!node) return "";
	const role = node.role || "node";
	const name = node.name || node.text || node.value || "";
	const ref = node.ref || "e" + node.id;
	return role + (name ? " \"" + name + "\"" : "") + " · " + ref;
}
function verificationSummary(verification) {
	if (!verification || verification.status === "not_applicable") return "";
	if (verification.status === "unavailable") return "locator verification: unavailable (no live snapshot)";
	const parts = (verification.checks || []).map((check) => {
		const cell = check.row + "/" + check.column;
		if (typeof check.count !== "number") return cell + ": " + (check.error || "invalid locator");
		return cell + ": " + check.count + (check.count === 1 ? " match" : " matches");
	});
	return "locator verification: " + (verification.status === "verified" ? "verified" : verification.status === "warning" ? "warning" : "invalid") + (parts.length ? " · " + parts.join("; ") : "");
}
function applySceneEvent(data) {
	if (!data || data.kind !== "scene" || data.event !== "changed") return;
	if (!state.scene || String(state.scene.path) !== String(data.path)) return;
	const previous = state.scene.revision || null;
	if (data.revision && previous === data.revision) return;
	if (state.edit) {
		state.sceneStale = {
			expected: previous,
			actual: data.revision || null,
			at: data.at
		};
		renderScene();
		toast("The scene changed on disk. Reload it before committing the preview.", true);
		return;
	}
	if (!data.revision) {
		state.sceneStale = {
			expected: previous,
			actual: null,
			at: data.at
		};
		renderScene();
		toast("The scene was deleted or is unreadable on disk.", true);
		return;
	}
	openScene(data.path).then((opened) => {
		if (opened) toast("The scene changed on disk and was reloaded.");
	});
}
function composerState() {
	return state.composer;
}
function cancelComposerWork() {
	const composer = composerState();
	composer.requestSeq += 1;
	composer.busy = false;
	clearTimeout(composer.locatorTimer);
}
function setInputValue(input, value) {
	if (!input || document.activeElement === input) return;
	if (input.value !== value) input.value = value;
}
function setComposerMessage(text, tone) {
	const composer = composerState();
	composer.message = text || "";
	composer.messageTone = tone || "";
	renderComposerMessage();
}
function invalidateComposerPreview() {
	cancelComposerWork();
	if (!state.edit) return;
	state.edit = null;
	state.pendingOp = null;
	state.verification = null;
	state.composer.lastOp = null;
}
function bestSuggestionLocator() {
	return state.suggestions.length ? state.suggestions[0].locator : "";
}
function composerPlatform() {
	return platformOfSelection() || state.composer.platform || "";
}
function autoColumnName() {
	const platform = composerPlatform();
	if (!platform) return "";
	const matches = sceneColumns().filter((column) => platformKey(column.platform) === platformKey(platform));
	return matches.length === 1 ? matches[0].name : "";
}
function composerCellValue() {
	const composer = composerState();
	const piece = findScenePiece(composer.row);
	const column = findSceneColumn(composer.column);
	return piece && column ? selectorFor(piece, column.platform) : "";
}
function syncComposerSelection() {
	const composer = composerState();
	if (!composer) return;
	const node = state.selectedNode;
	const id = node ? node.id : 0;
	const key = node ? [
		node.id,
		node.role,
		node.name,
		node.text
	].join("|") : "";
	if (id === composer.selectionId && key === composer.selectionKey) return;
	const changed = id !== composer.selectionId;
	composer.selectionId = id;
	composer.selectionKey = key;
	composer.selectionLabel = nodeSelectionLabel(node);
	if (changed) {
		cancelComposerWork();
		state.edit = null;
		state.pendingOp = null;
		state.verification = null;
		composer.lastOp = null;
		composer.prompt = null;
		composer.message = "";
		composer.messageTone = "";
		if (composer.rowMode === "new") {
			composer.row = node ? nodeSeedName(node) : "";
			composer.rowTouched = false;
		}
		composer.locatorTouched = false;
		composer.locator = bestSuggestionLocator();
		composer.locatorInfo = null;
	}
	const platform = platformOfSelection();
	if (!composer.platformTouched && platform) composer.platform = platform;
	if (!composer.columnTouched || !findSceneColumn(composer.column)) {
		composer.column = autoColumnName();
		composer.columnTouched = false;
	}
	if (composer.rowMode === "existing" && composer.row && !findScenePiece(composer.row)) {
		composer.row = "";
		composer.rowTouched = false;
	}
	renderComposer();
	if (composer.locator) scheduleComposerResolve();
}
function applyComposerSuggestions(suggestions) {
	const composer = composerState();
	if (!composer || composer.selectionId !== state.selectedId) return;
	if (!composer.locatorTouched) {
		composer.locator = suggestions.length ? suggestions[0].locator : "";
		composer.locatorInfo = null;
		setInputValue(byId("composer-locator"), composer.locator);
	}
	renderComposerSuggestions();
	renderComposerLocatorState();
	renderComposerActions();
	if (composer.locator) scheduleComposerResolve();
}
function setComposerLocator(value, touched) {
	const composer = composerState();
	composer.locator = value;
	composer.locatorTouched = Boolean(touched);
	composer.locatorInfo = null;
	composer.prompt = null;
	invalidateComposerPreview();
	renderComposer();
	if (composer.locator) scheduleComposerResolve();
}
function onComposerLocatorInput(event) {
	const composer = composerState();
	composer.locator = event.target.value;
	composer.locatorTouched = true;
	composer.locatorInfo = null;
	composer.prompt = null;
	invalidateComposerPreview();
	renderComposerLocatorState();
	renderComposerActions();
	scheduleComposerResolve();
}
function scheduleComposerResolve() {
	const composer = composerState();
	clearTimeout(composer.locatorTimer);
	const locator = composer.locator.trim();
	if (!locator) {
		composer.locatorInfo = null;
		renderComposerLocatorState();
		return;
	}
	const seq = composer.locatorSeq + 1;
	composer.locatorSeq = seq;
	composer.locatorTimer = setTimeout(async () => {
		try {
			const data = await api("/api/locator/resolve?locator=" + encodeURIComponent(locator));
			if (seq !== composer.locatorSeq) return;
			composer.locatorInfo = {
				count: data.count,
				unique: data.unique
			};
		} catch (error) {
			if (seq !== composer.locatorSeq) return;
			composer.locatorInfo = { error: error.message };
		}
		renderComposerLocatorState();
		renderComposerActions();
	}, 260);
}
function renderComposerLocatorState() {
	const element = byId("composer-locator-state");
	if (!element) return;
	const composer = composerState();
	clear(element);
	element.className = "result";
	if (!composer.locator.trim()) {
		element.textContent = "Pick a candidate or type a locator.";
		return;
	}
	const info = composer.locatorInfo;
	if (!info) {
		element.textContent = "Checking the live snapshot…";
		return;
	}
	if (info.error) {
		element.textContent = "Live match check unavailable: " + info.error;
		element.classList.add("warn");
		return;
	}
	if (!info.count) {
		element.textContent = "0 matches in the current snapshot.";
		element.classList.add("warn");
		return;
	}
	if (info.count === 1) {
		element.textContent = "1 match · unique";
		element.classList.add("ok");
		return;
	}
	element.textContent = info.count + " matches · not unique";
	element.classList.add("warn");
}
function renderComposerSuggestions() {
	renderComposerSuggestionsView(byId("composer-suggestions"), {
		suggestions: state.suggestions || [],
		selectedId: state.selectedId,
		onPick: (suggestion) => setComposerLocator(suggestion.locator, true)
	});
}
function renderComposerRows() {
	const container = byId("composer-rows");
	const composer = composerState();
	if (composer.rowMode !== "existing") return;
	const filter = composer.existingFilter.trim().toLowerCase();
	const all = scenePieces();
	const pieces = all.filter((piece) => !filter || piece.name.toLowerCase().includes(filter)).slice(0, 80);
	const column = findSceneColumn(composer.column);
	renderComposerRowsView(container, {
		allCount: all.length,
		pieces,
		activeRow: composer.row,
		column,
		selectorFor: (piece, platform) => selectorFor(piece, platform),
		onSelect: selectComposerRow
	});
}
function selectComposerRow(name) {
	const composer = composerState();
	composer.row = name;
	composer.rowTouched = true;
	composer.prompt = null;
	const piece = findScenePiece(name);
	const column = findSceneColumn(composer.column);
	const raw = piece && column ? selectorFor(piece, column.platform) : "";
	if (raw) {
		composer.locator = raw;
		composer.locatorTouched = true;
	} else if (!composer.locatorTouched) composer.locator = bestSuggestionLocator();
	invalidateComposerPreview();
	renderComposer();
	if (composer.locator) scheduleComposerResolve();
}
function setComposerRowMode(mode) {
	const composer = composerState();
	if (composer.rowMode === mode) return;
	composer.rowMode = mode;
	composer.prompt = null;
	invalidateComposerPreview();
	if (mode === "existing") {
		if (!findScenePiece(composer.row)) {
			composer.row = "";
			composer.rowTouched = false;
		}
	} else {
		composer.row = state.selectedNode ? nodeSeedName(state.selectedNode) : "";
		composer.rowTouched = false;
	}
	renderComposer();
}
function selectComposerCell(row, column, raw) {
	const composer = composerState();
	composer.rowMode = "existing";
	composer.row = row;
	composer.rowTouched = true;
	composer.column = column;
	composer.columnTouched = true;
	composer.prompt = null;
	if (raw) {
		composer.locator = raw;
		composer.locatorTouched = true;
	}
	invalidateComposerPreview();
	renderComposer();
	if (composer.locator) scheduleComposerResolve();
}
function renderComposerColumns() {
	const container = byId("composer-columns");
	const composer = composerState();
	const columns = sceneColumns();
	const active = findSceneColumn(composer.column);
	const platform = composerPlatform();
	const matches = platform ? columns.filter((column) => platformKey(column.platform) === platformKey(platform)) : [];
	let hint = "Choose the target column.";
	if (!columns.length) hint = "This scene has no platform columns yet.";
	else if (platform && !matches.length) hint = "No " + platform + " column in this scene.";
	else if (matches.length > 1 && !active) hint = "Several " + platform + " columns; choose one.";
	else if (active) hint = "Writing to " + active.name + " (" + active.platform + ").";
	else if (composer.column) hint = "Writing to " + composer.column + ".";
	renderComposerColumnsView(container, {
		columns,
		activeColumn: composer.column,
		composerPlatformValue: composer.platform || "",
		showPlatformSelect: !platformOfSelection(),
		platforms: SCENE_PLATFORMS,
		hint,
		addPlatform: platform && !matches.length ? platform : "",
		onSelectColumn: (name) => {
			composer.column = name;
			composer.columnTouched = true;
			composer.prompt = null;
			invalidateComposerPreview();
			renderComposer();
			if (composer.locator) scheduleComposerResolve();
		},
		onPlatformChange: (value) => {
			composer.platform = value;
			composer.platformTouched = true;
			composer.prompt = null;
			invalidateComposerPreview();
			if (!composer.columnTouched) composer.column = autoColumnName();
			renderComposer();
		},
		onAddColumn: (target) => {
			previewScene({
				kind: "add_column",
				platform: target
			});
		}
	});
}
function renderComposerRowState() {
	const element = byId("composer-row-state");
	if (!element) return;
	const composer = composerState();
	if (composer.rowMode === "new") element.textContent = composer.row ? "Creates a new piece row." : "Name the new piece.";
	else if (composer.row) element.textContent = composerCellValue() ? "Replaces the locator in an existing row." : "Fills an empty cell in an existing row.";
	else element.textContent = "Choose an existing piece.";
	const columnState = byId("composer-column-state");
	if (!columnState) return;
	const active = findSceneColumn(composer.column);
	if (active) columnState.textContent = "Auto-filled for " + (active.platform || "the scene") + ".";
	else if (composerPlatform()) columnState.textContent = "No matching column yet.";
	else columnState.textContent = "Choose a platform or column.";
}
function renderComposerProgress() {
	const list = byId("composer-progress");
	if (!list) return;
	const composer = composerState();
	const elementDone = Boolean(composer.locator.trim());
	const rowDone = composer.rowMode === "new" ? Boolean(composer.row.trim()) : Boolean(findScenePiece(composer.row));
	const columnDone = Boolean(findSceneColumn(composer.column));
	const complete = {
		element: elementDone,
		row: rowDone,
		column: columnDone,
		review: Boolean(state.edit)
	};
	let current = "element";
	if (elementDone) current = "row";
	if (elementDone && rowDone) current = "column";
	if (elementDone && rowDone && columnDone) current = "review";
	for (const step of list.querySelectorAll("[data-progress-step]")) {
		const key = step.dataset.progressStep || "";
		const active = key === current;
		const done = Boolean(complete[key]);
		step.classList.toggle("is-current", active);
		step.classList.toggle("is-complete", done && !active);
		if (active) step.setAttribute("aria-current", "step");
		else step.removeAttribute("aria-current");
	}
	for (const section of byId("composer").querySelectorAll("[data-composer-step]")) {
		const key = section.dataset.composerStep || "";
		section.classList.toggle("is-current", key === current);
		section.classList.toggle("is-complete", Boolean(complete[key]) && key !== current);
	}
}
function renderComposerActions() {
	renderComposerProgress();
	const preview = byId("composer-preview");
	if (!preview) return;
	const commit = byId("composer-commit");
	const discard = byId("composer-discard");
	const composer = composerState();
	const editing = Boolean(state.edit);
	preview.hidden = editing;
	commit.hidden = !editing;
	discard.hidden = !editing;
	const hasLocator = Boolean(composer.locator.trim());
	const hasRow = composer.rowMode === "new" ? Boolean(composer.row.trim()) : Boolean(findScenePiece(composer.row));
	const hasColumn = Boolean(findSceneColumn(composer.column));
	preview.disabled = !hasLocator || !hasRow || !hasColumn || composer.busy || Boolean(composer.prompt);
	preview.textContent = composer.rowMode === "new" ? "Preview new row" : composerCellValue() ? "Preview replacement" : "Preview fill";
	commit.disabled = !editing || Boolean(state.edit && state.edit.has_errors) || composer.busy;
	commit.textContent = "Commit";
}
function opSummary(op) {
	if (!op) return "Scene edit";
	if (op.kind === "add_element") return "Add new row \"" + op.row + "\"";
	if (op.kind === "fill_cell") return "Fill \"" + op.row + "\" / \"" + op.column + "\"";
	if (op.kind === "replace_cell") return "Replace \"" + op.row + "\" / \"" + op.column + "\"";
	if (op.kind === "rename_row") return "Rename \"" + op.row + "\" to \"" + op.new_name + "\"";
	if (op.kind === "remove_row") return "Remove row \"" + op.row + "\"";
	if (op.kind === "add_column") return "Add column for " + op.platform;
	return op.kind;
}
function renderComposerDiff() {
	const box = byId("composer-diff");
	if (!box) return;
	if (!state.edit) {
		box.hidden = true;
		clear(box);
		return;
	}
	box.hidden = false;
	clear(box);
	const head = document.createElement("div");
	head.className = "composer-diff-head";
	head.textContent = opSummary(state.composer.lastOp) + " · preview " + String(state.edit.revision || "").slice(0, 12) + (state.edit.has_errors ? " · diagnostics: " + (state.edit.diagnostics || []).join("; ") : "");
	box.appendChild(head);
	const pre = document.createElement("pre");
	for (const line of String(state.edit.diff || "(no textual diff)").split("\n")) {
		const span = document.createElement("div");
		span.textContent = line;
		if (line.startsWith("+") && !line.startsWith("+++")) span.className = "diff-add";
		else if (line.startsWith("-") && !line.startsWith("---")) span.className = "diff-del";
		pre.appendChild(span);
	}
	box.appendChild(pre);
}
function renderComposerMessage() {
	const element = byId("composer-message");
	if (!element) return;
	const composer = composerState();
	clear(element);
	element.className = "result" + (composer.messageTone ? " " + composer.messageTone : "");
	if (composer.message) {
		const text = document.createElement("div");
		text.textContent = composer.message;
		element.appendChild(text);
	}
	const prompt = composer.prompt;
	if (!prompt) return;
	const row = document.createElement("div");
	row.className = "row";
	if (prompt.kind === "replace") {
		row.appendChild(makeButton("Preview replacement", () => {
			composer.prompt = null;
			previewScene(Object.assign({}, prompt.op, { confirm: true }));
		}, "button button-primary"));
		row.appendChild(makeButton("Cancel", () => {
			composer.prompt = null;
			composer.message = "";
			composer.messageTone = "";
			renderComposer();
		}, "button button-secondary"));
	} else if (prompt.kind === "reload") row.appendChild(makeButton("Reload scene", () => {
		if (state.scene) openScene(state.scene.path);
	}, "button button-primary"));
	else if (prompt.kind === "add_column") {
		row.appendChild(makeButton("Add " + prompt.suggested + " column", () => {
			state.pendingOp = { op: prompt.op };
			composer.prompt = null;
			previewScene({
				kind: "add_column",
				platform: prompt.platform
			});
		}, "button button-primary"));
		row.appendChild(makeButton("Cancel", () => {
			composer.prompt = null;
			composer.message = "";
			composer.messageTone = "";
			renderComposer();
		}, "button button-secondary"));
	} else if (prompt.kind === "ambiguous") for (const candidate of prompt.candidates || []) row.appendChild(makeButton(candidate, () => {
		composer.column = candidate;
		composer.columnTouched = true;
		composer.prompt = null;
		previewScene(Object.assign({}, prompt.op, { column: candidate }));
	}, "button button-secondary"));
	element.appendChild(row);
	if (prompt.kind === "replace" && prompt.diff) {
		const pre = document.createElement("pre");
		pre.textContent = prompt.diff;
		element.appendChild(pre);
	}
}
function renderComposer() {
	const root = byId("composer");
	if (!root) return;
	const composer = composerState();
	if (!state.scene) {
		root.hidden = true;
		return;
	}
	root.hidden = false;
	const selection = byId("composer-selection");
	if (selection) selection.textContent = composer.selectionLabel || "Select an element in the tree or on the screenshot.";
	setInputValue(byId("composer-locator"), composer.locator);
	setInputValue(byId("composer-row"), composer.row);
	byId("composer-row-new").classList.toggle("is-active", composer.rowMode === "new");
	byId("composer-row-existing").classList.toggle("is-active", composer.rowMode === "existing");
	byId("composer-row-new").setAttribute("aria-pressed", composer.rowMode === "new" ? "true" : "false");
	byId("composer-row-existing").setAttribute("aria-pressed", composer.rowMode === "existing" ? "true" : "false");
	byId("composer-row-field").hidden = composer.rowMode !== "new";
	byId("composer-existing").hidden = composer.rowMode !== "existing";
	setInputValue(byId("composer-row-filter"), composer.existingFilter);
	renderComposerSuggestions();
	renderComposerLocatorState();
	renderComposerRows();
	renderComposerColumns();
	renderComposerRowState();
	renderComposerDiff();
	renderComposerActions();
	renderComposerMessage();
}
function focusComposer() {
	activatePanel("scenes");
	if (!state.scene) {
		toast("Open or create a scene first.", true);
		byId("scene-search").focus();
		return;
	}
	const composer = composerState();
	composer.rowMode = "new";
	composer.row = state.selectedNode ? nodeSeedName(state.selectedNode) : "";
	composer.rowTouched = false;
	if (!composer.locatorTouched) composer.locator = bestSuggestionLocator();
	composer.prompt = null;
	invalidateComposerPreview();
	renderComposer();
	byId("composer").scrollIntoView({
		behavior: "smooth",
		block: "nearest"
	});
	byId("composer-locator").focus();
}
async function refreshScenes() {
	state.sceneList = (await api("/api/scenes")).scenes || [];
	const list = byId("scene-list");
	if (!list) return;
	clear(list);
	for (const scene of state.sceneList) {
		const option = document.createElement("option");
		option.value = scene.path;
		option.label = scene.name + " · " + scene.bytes + " B";
		list.appendChild(option);
	}
	if (state.scene) setInputValue(byId("scene-search"), state.scene.path);
	else if (!state.sceneList.length) byId("scene-meta").textContent = "No scenes found. Create one with New scene…";
}
function openSceneFromInput() {
	const value = byId("scene-search").value.trim();
	if (!value) {
		toast("Choose a scene first.", true);
		return;
	}
	const match = state.sceneList.find((scene) => scene.path === value) || state.sceneList.find((scene) => scene.name === value);
	openScene(match ? match.path : value);
}
async function openScene(path) {
	const wanted = path || byId("scene-search").value.trim();
	if (!wanted) {
		toast("Choose a scene first.", true);
		return false;
	}
	const previousPath = state.scene ? state.scene.path : "";
	cancelComposerWork();
	try {
		const scene = await api("/api/scenes/open?path=" + encodeURIComponent(wanted));
		state.scene = scene;
		state.edit = null;
		state.pendingOp = null;
		state.sceneStale = null;
		state.verification = null;
		state.renamingRow = null;
		const composer = composerState();
		composer.prompt = null;
		composer.message = "";
		composer.messageTone = "";
		composer.locatorInfo = null;
		if (previousPath !== scene.path) {
			composer.rowMode = "new";
			composer.row = state.selectedNode ? nodeSeedName(state.selectedNode) : "";
			composer.rowTouched = false;
			composer.column = "";
			composer.columnTouched = false;
			composer.locator = bestSuggestionLocator();
			composer.locatorTouched = false;
			composer.existingFilter = "";
		}
		const platform = platformOfSelection();
		if (!composer.platformTouched && platform) composer.platform = platform;
		if (!composer.columnTouched || !findSceneColumn(composer.column)) {
			composer.column = autoColumnName();
			composer.columnTouched = false;
		}
		if (composer.rowMode === "existing" && composer.row && !findScenePiece(composer.row)) {
			composer.row = "";
			composer.rowTouched = false;
		}
		setInputValue(byId("scene-search"), scene.path);
		renderScene();
		if (composer.locator) scheduleComposerResolve();
		return true;
	} catch (error) {
		toast(error.message, true);
		return false;
	}
}
function toggleSceneCreate(show) {
	const form = byId("scene-create");
	const want = typeof show === "boolean" ? show : form.hidden;
	form.hidden = !want;
	if (!want) return;
	const platforms = byId("scene-new-platforms");
	if (!platforms.value) platforms.value = composerPlatform() || "android";
	byId("scene-new-path").focus();
}
async function createSceneFromForm() {
	const pathInput = byId("scene-new-path");
	const nameInput = byId("scene-new-name");
	const platformsInput = byId("scene-new-platforms");
	let path = pathInput.value.trim();
	let name = nameInput.value.trim();
	if (!path) {
		toast("Enter a scene path.", true);
		pathInput.focus();
		return;
	}
	if (!path.toLowerCase().endsWith(".scene")) path += ".scene";
	if (!name) name = (path.split("/").pop() || "").replace(/\.scene$/i, "");
	const platforms = platformsInput.value.split(",").map((value) => value.trim()).filter(Boolean);
	try {
		const result = await api("/api/scenes/create", { body: {
			path,
			name,
			platforms
		} });
		toast("Created " + (result.path || path) + ".");
		await refreshScenes();
		await openScene(result.path || path);
		toggleSceneCreate(false);
		pathInput.value = "";
		nameInput.value = "";
	} catch (error) {
		toast(error.message, true);
	}
}
function renderSceneMeta() {
	const meta = byId("scene-meta");
	const status = byId("scene-status");
	if (!meta || !status) return;
	const scene = state.scene;
	if (!scene) {
		meta.textContent = state.sceneList.length ? "No scene open." : "No scenes found. Create one with New scene…";
		status.hidden = true;
		return;
	}
	const doc = sceneDocument() || scene;
	const columns = (doc.columns || []).map((column) => column.name + (column.platform ? " (" + column.platform + ")" : "")).join(", ");
	const lines = [
		scene.path,
		"revision " + String(scene.revision || "").slice(0, 12),
		"columns: " + (columns || "(none)")
	];
	if (state.edit) lines.push("preview pending — not committed");
	if (state.sceneStale) {
		const previous = String(state.sceneStale.expected || "").slice(0, 12);
		const current = state.sceneStale.actual ? String(state.sceneStale.actual).slice(0, 12) : "missing";
		lines.push("changed on disk: " + previous + " → " + current + "; reload before committing");
	}
	if (doc.has_errors) lines.push("diagnostics: " + (doc.diagnostics || []).join("; "));
	else lines.push("valid");
	const verification = verificationSummary(state.verification);
	if (verification) lines.push(verification);
	meta.textContent = lines.join("\n");
	status.hidden = false;
	status.className = "status-pill";
	if (state.sceneStale) {
		status.textContent = "stale";
		status.classList.add("error");
	} else if (doc.has_errors) {
		status.textContent = "errors";
		status.classList.add("error");
	} else if (state.edit) {
		status.textContent = "preview";
		status.classList.add("warn");
	} else {
		status.textContent = "valid";
		status.classList.add("on");
	}
}
function renderSceneTable() {
	const container = byId("scene-table");
	const scrollTop = container.scrollTop;
	const scrollLeft = container.scrollLeft;
	const doc = sceneDocument();
	if (!doc) {
		renderSceneTableView(container, {
			hasScene: false,
			hasColumns: false,
			columns: [],
			pieces: [],
			renamingRow: state.renamingRow,
			composerRow: "",
			composerColumn: "",
			editColumn: null,
			selectorFor: (piece, platform) => selectorFor(piece, platform),
			onSelectCell: selectComposerCell,
			onRenameStart: () => {},
			onRenameCommit: () => {},
			onRenameCancel: () => {},
			onRemove: () => {}
		});
		return;
	}
	const columns = (doc.columns || []).filter((column) => Boolean(column.platform));
	const pieces = doc.scene && doc.scene.pieces || [];
	const count = byId("scene-table-count");
	if (count) count.textContent = pieces.length + (pieces.length === 1 ? " piece" : " pieces");
	const composer = composerState();
	renderSceneTableView(container, {
		hasScene: true,
		hasColumns: columns.length > 0,
		columns,
		pieces: columns.length ? pieces : [],
		renamingRow: state.renamingRow,
		composerRow: composer.row,
		composerColumn: composer.column,
		editColumn: state.edit ? state.edit.column || null : null,
		selectorFor: (piece, platform) => selectorFor(piece, platform),
		onSelectCell: selectComposerCell,
		onRenameStart: (name) => {
			state.renamingRow = name;
			renderSceneTable();
		},
		onRenameCommit: commitRename,
		onRenameCancel: () => {
			state.renamingRow = null;
			renderSceneTable();
		},
		onRemove: removeSceneRow
	});
	container.scrollTop = scrollTop;
	container.scrollLeft = scrollLeft;
}
function commitRename(oldName, newName) {
	const name = String(newName || "").trim();
	if (!name) {
		toast("Enter a piece name.", true);
		return;
	}
	state.renamingRow = null;
	if (name === oldName) {
		renderSceneTable();
		return;
	}
	const composer = composerState();
	composer.rowMode = "existing";
	composer.row = oldName;
	composer.rowTouched = true;
	previewScene({
		kind: "rename_row",
		row: oldName,
		new_name: name
	});
}
function removeSceneRow(name) {
	const composer = composerState();
	composer.rowMode = "existing";
	composer.row = name;
	composer.rowTouched = true;
	previewScene({
		kind: "remove_row",
		row: name
	});
}
function renderSceneActions() {
	const actions = byId("scene-actions");
	if (!actions) return;
	clear(actions);
	if (!state.scene) return;
	actions.appendChild(makeButton("Validate scene", validateScene, "button button-secondary small"));
	actions.appendChild(makeButton("Undo last inspector edit", undoScene, "button button-secondary small"));
}
function renderScene() {
	renderSceneMeta();
	renderSceneTable();
	renderSceneActions();
	renderComposer();
}
function previewComposer() {
	const composer = composerState();
	if (!state.scene) {
		toast("Open a scene first.", true);
		return;
	}
	composer.prompt = null;
	const locator = composer.locator.trim();
	if (!locator) {
		setComposerMessage("Enter or pick a locator.", "warn");
		return;
	}
	const column = findSceneColumn(composer.column);
	if (!column) {
		setComposerMessage("Choose a column for this element.", "warn");
		return;
	}
	const row = composer.row.trim();
	if (!row) {
		setComposerMessage(composer.rowMode === "new" ? "Name the new piece." : "Choose an existing piece.", "warn");
		return;
	}
	let op;
	if (composer.rowMode === "new") op = {
		kind: "add_element",
		row,
		column: column.name,
		locator
	};
	else {
		const piece = findScenePiece(row);
		if (!piece) {
			setComposerMessage("The selected piece no longer exists; choose it again.", "warn");
			return;
		}
		op = selectorFor(piece, column.platform) ? {
			kind: "replace_cell",
			row,
			column: column.name,
			locator,
			confirm: false
		} : {
			kind: "fill_cell",
			row,
			column: column.name,
			locator
		};
	}
	composer.message = "";
	composer.messageTone = "";
	previewScene(op);
}
async function previewScene(op) {
	if (!state.scene) {
		toast("Open a scene first.", true);
		return;
	}
	const composer = composerState();
	const seq = composer.requestSeq + 1;
	composer.requestSeq = seq;
	composer.busy = true;
	composer.prompt = null;
	composer.message = "";
	composer.messageTone = "";
	renderComposerActions();
	try {
		const edit = await api("/api/scenes/preview", { body: {
			path: state.scene.path,
			base_revision: state.scene.revision,
			op
		} });
		if (seq !== composer.requestSeq) return;
		state.edit = edit;
		state.sceneStale = null;
		state.verification = null;
		composer.lastOp = op;
		composer.busy = false;
		renderScene();
	} catch (error) {
		if (seq !== composer.requestSeq) return;
		composer.busy = false;
		if (error.code === "SCENE_CONFIRM_REQUIRED") {
			composer.prompt = {
				kind: "replace",
				op,
				diff: error.details && error.details.diff || ""
			};
			composer.message = "This cell already contains a locator. Confirm the replacement preview.";
			composer.messageTone = "warn";
		} else if (error.code === "AMBIGUOUS_COLUMN") {
			composer.prompt = {
				kind: "ambiguous",
				op,
				candidates: error.details && error.details.candidates || []
			};
			composer.message = error.message;
			composer.messageTone = "warn";
		} else if (error.code === "MISSING_COLUMN" && op.kind !== "add_column") {
			const details = error.details || {};
			composer.prompt = {
				kind: "add_column",
				op,
				platform: details.platform,
				suggested: details.suggested || details.platform
			};
			composer.message = error.message;
			composer.messageTone = "warn";
		} else if (error.code === "SCENE_CONFLICT") {
			state.sceneStale = state.sceneStale || {
				expected: state.scene.revision,
				actual: null
			};
			composer.prompt = { kind: "reload" };
			composer.message = "The scene changed on disk. Reload it before previewing again.";
			composer.messageTone = "error";
		} else {
			composer.message = error.message;
			composer.messageTone = "error";
		}
		renderScene();
	}
}
function discardComposerPreview() {
	cancelComposerWork();
	state.edit = null;
	state.pendingOp = null;
	state.verification = null;
	const composer = composerState();
	composer.lastOp = null;
	composer.prompt = null;
	composer.message = "";
	composer.messageTone = "";
	renderScene();
}
async function commitEdit(edit) {
	const composer = composerState();
	const op = composer.lastOp;
	composer.requestSeq = composer.requestSeq + 1;
	composer.busy = true;
	renderComposerActions();
	try {
		const result = await api("/api/scenes/commit", { body: { edit_id: edit.edit_id } });
		const pending = state.pendingOp;
		state.pendingOp = null;
		state.edit = null;
		composer.lastOp = null;
		composer.prompt = null;
		await refreshScenes();
		await openScene(result.path);
		state.verification = result.verification || null;
		if (pending && pending.op) await previewScene(pending.op);
		if (op) {
			if (op.kind === "add_element" || op.kind === "fill_cell" || op.kind === "replace_cell") {
				composer.rowMode = "existing";
				composer.row = op.row ?? "";
				composer.rowTouched = true;
				composer.column = op.column || composer.column;
				composer.columnTouched = Boolean(op.column);
				composer.locator = op.locator ?? "";
				composer.locatorTouched = true;
			} else if (op.kind === "rename_row") {
				composer.rowMode = "existing";
				composer.row = op.new_name ?? "";
				composer.rowTouched = true;
			} else if (op.kind === "remove_row") {
				if (composer.row === op.row) {
					composer.row = "";
					composer.rowTouched = false;
				}
			}
		}
		const verification = result.verification || {};
		let message = "Committed " + result.path + " (" + String(result.revision || "").slice(0, 12) + ").";
		let tone = "";
		if (verification.status === "verified") {
			message += " Locator verified.";
			tone = "ok";
		} else if (verification.status === "warning" || verification.status === "invalid") {
			message += " " + verificationSummary(verification) + ".";
			tone = "warn";
		} else if (verification.status === "unavailable") message += " Attach a device to verify the written locator.";
		composer.message = message;
		composer.messageTone = tone;
		composer.busy = false;
		renderScene();
		if (composer.locator) scheduleComposerResolve();
		toast(message, tone === "warn");
	} catch (error) {
		composer.busy = false;
		composer.message = error.message;
		composer.messageTone = "error";
		renderScene();
	}
}
async function validateScene() {
	if (!state.scene) {
		toast("Open a scene first.", true);
		return;
	}
	try {
		const doc = (await api("/api/scenes/preview", { body: {
			path: state.scene.path,
			op: { kind: "validate" }
		} })).document || {};
		const composer = composerState();
		composer.message = doc.has_errors ? "Validation errors: " + (doc.diagnostics || []).join("; ") : "Scene is valid.";
		composer.messageTone = doc.has_errors ? "error" : "ok";
		renderComposerMessage();
		toast(doc.has_errors ? "Validation found errors:\n" + (doc.diagnostics || []).join("\n") : "Scene is valid.", doc.has_errors);
	} catch (error) {
		toast(error.message, true);
	}
}
async function undoScene() {
	if (!state.scene) {
		toast("Open a scene first.", true);
		return;
	}
	try {
		const result = await api("/api/scenes/undo", { body: { path: state.scene.path } });
		await refreshScenes();
		await openScene(result.path);
		const composer = composerState();
		composer.message = "Undid the last inspector edit; restored revision " + String(result.revision || "").slice(0, 12) + ".";
		composer.messageTone = "ok";
		renderComposerMessage();
		toast("Undid the last inspector edit for " + result.path + ".");
	} catch (error) {
		toast(error.message, true);
	}
}
async function loadScreenshot() {
	if (state.screenshotBusy) return;
	if (state.frozen || !state.status || !state.status.attached) return;
	state.screenshotBusy = true;
	try {
		const query = "?t=" + Date.now() + (TOKEN ? "&token=" + encodeURIComponent(TOKEN) : "");
		const response = await fetch("/api/screenshot" + query, { headers: authHeaders() });
		if (!response.ok) {
			let message = "screenshot request failed with HTTP " + response.status;
			try {
				const payload = await response.json();
				if (payload && payload.error && payload.error.message) message = payload.error.message;
			} catch (error) {}
			throw new Error(message);
		}
		const blob = await response.blob();
		const objectUrl = URL.createObjectURL(blob);
		const image = byId("screenshot");
		await new Promise((resolve, reject) => {
			image.onload = () => resolve();
			image.onerror = () => reject(/* @__PURE__ */ new Error("the screenshot could not be decoded"));
			image.src = objectUrl;
		});
		URL.revokeObjectURL(objectUrl);
		state.hasFrame = true;
		state.screenshotFailures = 0;
		state.frameNote = "";
		state.frameTone = frameToneOf(image);
		byId("stage-empty").hidden = true;
		drawOverlay();
		renderStatus();
	} catch (error) {
		state.screenshotFailures = Math.min(6, state.screenshotFailures + 1);
		state.frameNote = state.screenshotFailures > 1 ? "screenshot unavailable" : "";
		state.frameTone = "";
		renderStatus();
	} finally {
		state.screenshotBusy = false;
		scheduleScreenshot();
	}
}
function scheduleScreenshot() {
	clearTimeout(state.screenshotTimer);
	if (state.frozen || !state.status || !state.status.attached) return;
	const backoff = Math.min(4e3, Math.max(100, state.pollMs) * Math.pow(2, state.screenshotFailures));
	state.screenshotTimer = setTimeout(loadScreenshot, state.screenshotFailures ? backoff : Math.max(100, state.pollMs));
}
function connectEvents() {
	const query = TOKEN ? "?token=" + encodeURIComponent(TOKEN) : "";
	const source = new EventSource("/api/events" + query);
	state.events = source;
	source.onopen = () => {
		state.eventsOk = true;
		renderStatus();
	};
	source.onerror = () => {
		state.eventsOk = false;
		renderStatus();
	};
	source.addEventListener("hello", (event) => {
		try {
			const data = JSON.parse(event.data);
			if (data.status) applyStatus(data.status);
		} catch (error) {}
	});
	source.addEventListener("snapshot", (event) => {
		try {
			const data = JSON.parse(event.data);
			if (data.status) applyStatus(data.status.status || data.status);
			if (state.frozen) return;
			if (data.snapshot) setSnapshot(data.snapshot);
		} catch (error) {
			toast("The inspector sent an unreadable snapshot.", true);
		}
	});
	source.addEventListener("update", (event) => {
		try {
			const data = JSON.parse(event.data);
			if (data.kind === "scene") {
				applySceneEvent(data);
				return;
			}
			if (data.status) applyStatus(data.status);
			if (data.kind === "status") return;
			if (state.frozen) return;
			if (data.kind === "full" && data.snapshot) {
				setSnapshot(data.snapshot);
				return;
			}
			if (data.kind === "delta" && data.delta) {
				if (!applyDelta(data.delta)) {
					refreshSnapshot();
					return;
				}
				const snapshot = state.snapshot;
				if (!snapshot) return;
				if (data.screen) snapshot.screen = data.screen;
				if (data.degraded) snapshot.degraded = data.degraded;
				if (typeof data.settled === "boolean") snapshot.settled = data.settled;
				state.nodeIndex = new Map((snapshot.nodes || []).map((node) => [node.id, node]));
				onSnapshot();
			}
		} catch (error) {
			refreshSnapshot();
		}
	});
	window.addEventListener("beforeunload", () => source.close());
}
function applyDelta(delta) {
	const snapshot = state.snapshot;
	if (!snapshot || !delta || delta.base_rev !== snapshot.rev) return false;
	let nodes = Array.isArray(snapshot.nodes) ? snapshot.nodes.slice() : [];
	const ops = Array.isArray(delta.ops) ? delta.ops : [];
	for (const op of ops) {
		if (!op || !op.op) continue;
		if (op.op === "remove") nodes = nodes.filter((node) => node.id !== op.id);
		else if (op.op === "update" && op.node) {
			const index = nodes.findIndex((node) => node.id === op.node.id);
			if (index >= 0) nodes[index] = op.node;
		} else if (op.op === "add" && op.node) nodes.push(op.node);
		else if (op.op === "move") {
			const node = nodes.find((candidate) => candidate.id === op.id);
			if (node) node.parent_id = op.parent_id;
		} else if (op.op === "reorder") {
			const index = new Map(nodes.map((node) => [node.id, node]));
			nodes = (op.ids || []).map((id) => index.get(id)).filter((node) => Boolean(node));
		}
	}
	snapshot.nodes = nodes;
	snapshot.rev = delta.rev;
	return true;
}
function storePreference(key, value) {
	try {
		localStorage.setItem(key, value);
	} catch (error) {}
}
function loadPreference(key, fallback) {
	try {
		return localStorage.getItem(key) || fallback;
	} catch (error) {
		return fallback;
	}
}
function applyTheme(theme) {
	const resolved = theme === "light" ? "light" : "dark";
	document.documentElement.dataset.theme = resolved;
	const button = byId("theme-toggle");
	if (button) {
		button.title = resolved === "light" ? "Switch to dark theme" : "Switch to light theme";
		button.setAttribute("aria-pressed", resolved === "light" ? "true" : "false");
	}
}
function initTheme() {
	const stored = loadPreference(THEME_KEY, "");
	if (stored === "light" || stored === "dark") {
		applyTheme(stored);
		return;
	}
	applyTheme(window.matchMedia && window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark");
}
function toggleTheme() {
	const next = document.documentElement.dataset.theme === "light" ? "dark" : "light";
	applyTheme(next);
	storePreference(THEME_KEY, next);
}
function activatePanel(name, options) {
	const target = name && [
		"elements",
		"locators",
		"scenes",
		"session"
	].includes(name) ? name : "elements";
	state.ui.panel = target;
	for (const tab of document.querySelectorAll("[data-panel-tab]")) {
		const active = tab.dataset.panelTab === target;
		tab.classList.toggle("is-active", active);
		tab.setAttribute("aria-selected", active ? "true" : "false");
		tab.tabIndex = active ? 0 : -1;
	}
	for (const pane of document.querySelectorAll("[data-panel]")) pane.classList.toggle("is-active", pane.dataset.panel === target);
	if (!(options && options.silent)) storePreference(PANEL_KEY, target);
	if (target === "session") renderStatus();
}
var FOCUSABLE = "button:not([disabled]), a[href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex=\"-1\"])";
function trapFocus(container, event) {
	if (event.key !== "Tab") return false;
	const items = Array.from(container.querySelectorAll(FOCUSABLE)).filter((element) => !element.hidden && element.getClientRects().length > 0);
	if (!items.length) return false;
	const first = items[0];
	const last = items[items.length - 1];
	if (event.shiftKey && (document.activeElement === first || !container.contains(document.activeElement))) {
		event.preventDefault();
		last.focus();
		return true;
	}
	if (!event.shiftKey && document.activeElement === last) {
		event.preventDefault();
		first.focus();
		return true;
	}
	return false;
}
function handleTabKey(event, name) {
	const order = [
		"elements",
		"locators",
		"scenes",
		"session"
	];
	const index = order.indexOf(name || "");
	if (index < 0) return;
	let next = null;
	if (event.key === "ArrowRight") next = (index + 1) % order.length;
	else if (event.key === "ArrowLeft") next = (index + order.length - 1) % order.length;
	else if (event.key === "Home") next = 0;
	else if (event.key === "End") next = order.length - 1;
	if (next === null) return;
	event.preventDefault();
	activatePanel(order[next]);
	const tab = document.querySelector("[data-panel-tab=\"" + order[next] + "\"]");
	if (tab) tab.focus();
}
function openShortcuts() {
	state.ui.shortcutsOpen = true;
	state.ui.shortcutsReturnFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
	byId("shortcuts").hidden = false;
	byId("shortcuts-close").focus();
}
function closeShortcuts() {
	state.ui.shortcutsOpen = false;
	byId("shortcuts").hidden = true;
	const previous = state.ui.shortcutsReturnFocus;
	state.ui.shortcutsReturnFocus = null;
	if (previous && typeof previous.focus === "function" && previous.isConnected) previous.focus();
}
function paletteCommands() {
	const attached = Boolean(state.status && state.status.attached);
	const selection = Boolean(state.selectedId && !state.selectionStale);
	const readonly = Boolean(state.status && state.status.lease && state.status.lease.mode === "readonly");
	const interactive = attached && !state.frozen && !readonly;
	return [
		{
			label: "Refresh snapshot and screenshot",
			group: "Session",
			glyph: "RF",
			run: refreshAll
		},
		{
			label: state.frozen ? "Unfreeze live updates" : "Freeze live updates",
			group: "Session",
			glyph: "FZ",
			when: attached,
			run: () => {
				byId("freeze").checked = !state.frozen;
				toggleFreeze();
			}
		},
		{
			label: "Attach selected device",
			group: "Session",
			glyph: "AT",
			when: !attached,
			run: attachDevice
		},
		{
			label: "Detach device",
			group: "Session",
			glyph: "DT",
			when: attached,
			run: detachDevice
		},
		{
			label: "Open session details",
			group: "Session",
			glyph: "SD",
			run: () => activatePanel("session")
		},
		{
			label: "Search elements",
			group: "Navigate",
			glyph: "SE",
			run: () => {
				activatePanel("elements");
				byId("tree-filter").focus();
			}
		},
		{
			label: "Open locator lab",
			group: "Navigate",
			glyph: "LL",
			run: () => {
				activatePanel("locators");
				byId("locator-input").focus();
			}
		},
		{
			label: "Open scene authoring",
			group: "Navigate",
			glyph: "SC",
			run: () => activatePanel("scenes")
		},
		{
			label: "New scene…",
			group: "Scenes",
			glyph: "NS",
			run: () => {
				activatePanel("scenes");
				if (byId("scene-create").hidden) toggleSceneCreate(true);
			}
		},
		{
			label: "Open scene…",
			group: "Scenes",
			glyph: "OS",
			run: () => {
				activatePanel("scenes");
				byId("scene-search").focus();
			}
		},
		{
			label: "Expand all elements",
			group: "Elements",
			glyph: "EX",
			run: expandAll
		},
		{
			label: "Collapse all elements",
			group: "Elements",
			glyph: "CO",
			run: collapseAll
		},
		{
			label: "Copy selected node JSON",
			group: "Clipboard",
			glyph: "CJ",
			when: Boolean(state.selectedNode),
			run: () => copyText(JSON.stringify(state.selectedNode, null, 2), "Node JSON")
		},
		{
			label: "Copy best locator for selection",
			group: "Clipboard",
			glyph: "CL",
			when: state.suggestions.length > 0,
			run: () => copyText(state.suggestions[0].locator, "Locator")
		},
		{
			label: "Copy snapshot JSON",
			group: "Clipboard",
			glyph: "CS",
			when: attached,
			run: () => copyText(JSON.stringify(state.snapshot || {}, null, 2), "Snapshot JSON")
		},
		{
			label: "Copy session status",
			group: "Clipboard",
			glyph: "CT",
			run: () => copyText(JSON.stringify(state.meta || state.status || {}, null, 2), "Status JSON")
		},
		{
			label: state.visualMode ? "Turn region selection off" : "Turn region selection on",
			group: "Input",
			glyph: "RG",
			when: attached,
			run: () => setVisualMode(!state.visualMode)
		},
		{
			label: "Tap selected element",
			group: "Input",
			glyph: "TP",
			when: interactive && selection,
			run: tapSelected
		},
		{
			label: "Send Back key",
			group: "Input",
			glyph: "BK",
			when: interactive,
			run: () => sendKey("back")
		},
		{
			label: "Send Home key",
			group: "Input",
			glyph: "HM",
			when: interactive,
			run: () => sendKey("home")
		},
		{
			label: "Send OK key",
			group: "Input",
			glyph: "OK",
			when: interactive,
			run: () => sendKey("ok")
		},
		{
			label: "Scroll down",
			group: "Input",
			glyph: "DN",
			when: interactive,
			run: () => sendScroll("down", 1)
		},
		{
			label: "Scroll up",
			group: "Input",
			glyph: "UP",
			when: interactive,
			run: () => sendScroll("up", 1)
		},
		{
			label: "Toggle colour theme",
			group: "Workspace",
			glyph: "TH",
			run: toggleTheme
		},
		{
			label: "Keyboard shortcuts",
			group: "Workspace",
			glyph: "KB",
			run: openShortcuts
		}
	].filter((command) => command.when !== false);
}
function closePalette() {
	state.ui.paletteOpen = false;
	byId("palette").hidden = true;
	const previous = state.ui.paletteReturnFocus;
	state.ui.paletteReturnFocus = null;
	if (previous && typeof previous.focus === "function" && previous.isConnected) previous.focus();
}
function renderPalette() {
	const input = byId("palette-input");
	const list = byId("palette-list");
	const query = input.value.trim().toLowerCase();
	const all = paletteCommands();
	const items = query ? all.filter((command) => (command.label + " " + command.group).toLowerCase().includes(query)) : all;
	state.ui.paletteItems = items;
	if (state.ui.paletteIndex >= items.length) state.ui.paletteIndex = Math.max(0, items.length - 1);
	renderPaletteList(list, {
		items,
		activeIndex: state.ui.paletteIndex,
		query: input.value.trim(),
		onRun: runPaletteCommand
	});
}
function runPaletteCommand(index) {
	const command = state.ui.paletteItems[index];
	if (!command) return;
	closePalette();
	try {
		command.run();
	} catch (error) {
		toast(error.message, true);
	}
}
function openPalette() {
	state.ui.paletteOpen = true;
	state.ui.paletteIndex = 0;
	state.ui.paletteReturnFocus = document.activeElement instanceof HTMLElement ? document.activeElement : null;
	const input = byId("palette-input");
	input.value = "";
	byId("palette").hidden = false;
	renderPalette();
	input.focus();
}
function handlePaletteKey(event) {
	if (!state.ui.paletteOpen) return;
	if (event.key === "Escape") {
		event.preventDefault();
		event.stopPropagation();
		closePalette();
	} else if (event.key === "ArrowDown") {
		event.preventDefault();
		event.stopPropagation();
		if (state.ui.paletteItems.length) {
			state.ui.paletteIndex = (state.ui.paletteIndex + 1) % state.ui.paletteItems.length;
			renderPalette();
		}
	} else if (event.key === "ArrowUp") {
		event.preventDefault();
		event.stopPropagation();
		if (state.ui.paletteItems.length) {
			state.ui.paletteIndex = (state.ui.paletteIndex - 1 + state.ui.paletteItems.length) % state.ui.paletteItems.length;
			renderPalette();
		}
	} else if (event.key === "Enter") {
		event.preventDefault();
		event.stopPropagation();
		runPaletteCommand(state.ui.paletteIndex);
	}
}
async function refreshAll() {
	await refreshStatus();
	await refreshSnapshot();
	loadScreenshot();
}
function initUi() {
	initTheme();
	activatePanel(loadPreference(PANEL_KEY, "elements"), { silent: true });
	const storedDetails = loadPreference(DETAILS_TAB_KEY, "overview");
	if ([
		"overview",
		"attributes",
		"raw"
	].includes(storedDetails)) state.ui.detailsTab = storedDetails;
	for (const tab of document.querySelectorAll("[data-panel-tab]")) {
		tab.addEventListener("click", () => activatePanel(tab.dataset.panelTab));
		tab.addEventListener("keydown", (event) => handleTabKey(event, tab.dataset.panelTab));
	}
	byId("theme-toggle").addEventListener("click", toggleTheme);
	byId("palette-open").addEventListener("click", openPalette);
	byId("palette-input").addEventListener("input", () => {
		state.ui.paletteIndex = 0;
		renderPalette();
	});
	byId("palette-input").addEventListener("keydown", handlePaletteKey);
	byId("palette").addEventListener("mousedown", (event) => {
		if (event.target === byId("palette")) closePalette();
	});
	byId("shortcuts-open").addEventListener("click", openShortcuts);
	byId("shortcuts-close").addEventListener("click", closeShortcuts);
	byId("shortcuts").addEventListener("mousedown", (event) => {
		if (event.target === byId("shortcuts")) closeShortcuts();
	});
	byId("sidebar-toggle").addEventListener("click", () => {
		document.body.classList.toggle("sidebar-collapsed");
		window.dispatchEvent(new Event("resize"));
	});
	byId("tree-filter-clear").addEventListener("click", clearTreeFilter);
	byId("stage-center").addEventListener("click", () => {
		const viewport = byId("stage-viewport");
		const stage = byId("stage");
		if (viewport && stage) stage.scrollIntoView({
			behavior: "smooth",
			block: "center",
			inline: "center"
		});
	});
	byId("footer-session").addEventListener("click", () => activatePanel("session"));
	byId("session-copy-snapshot").addEventListener("click", () => {
		copyText(JSON.stringify(state.snapshot || {}, null, 2), "Snapshot JSON");
	});
	byId("session-copy-status").addEventListener("click", () => {
		copyText(JSON.stringify(state.meta || state.status || {}, null, 2), "Status JSON");
	});
}
function bindUi() {
	initUi();
	byId("attach").addEventListener("click", attachDevice);
	byId("device-select").addEventListener("change", refreshSelectedDeviceApps);
	byId("detach").addEventListener("click", detachDevice);
	byId("app-open").addEventListener("click", () => switchApp("launch"));
	byId("app-activate").addEventListener("click", () => switchApp("activate"));
	byId("app-terminate").addEventListener("click", () => switchApp("terminate"));
	byId("app-background").addEventListener("click", () => switchApp("background"));
	byId("system-notifications").addEventListener("click", () => openSystem("notifications"));
	byId("system-settings").addEventListener("click", () => openSystem("settings"));
	byId("freeze").addEventListener("change", toggleFreeze);
	byId("refresh").addEventListener("click", refreshAll);
	byId("expand-all").addEventListener("click", expandAll);
	byId("collapse-all").addEventListener("click", collapseAll);
	byId("tree-filter").addEventListener("input", onFilterInput);
	byId("tree-filter").addEventListener("keydown", (event) => {
		if (event.key === "Escape" && event.shiftKey) {
			event.preventDefault();
			clearTreeFilter();
		}
	});
	byId("tree").addEventListener("scroll", () => {
		window.requestAnimationFrame(renderTree);
	});
	byId("resolve").addEventListener("click", () => resolveLocator(void 0, { reveal: false }));
	byId("verify").addEventListener("click", verifyLocator);
	byId("clear-matches").addEventListener("click", clearMatches);
	byId("locator-input").addEventListener("keydown", (event) => {
		if (event.key === "Enter") resolveLocator(void 0, { reveal: true });
	});
	let locatorTimer = 0;
	byId("locator-input").addEventListener("input", (event) => {
		clearTimeout(locatorTimer);
		const value = event.target.value.trim();
		if (!looksLikeLocator(value)) return;
		locatorTimer = setTimeout(() => resolveLocator(value, { quiet: true }), 300);
	});
	byId("scene-open").addEventListener("click", openSceneFromInput);
	byId("scene-search").addEventListener("keydown", (event) => {
		if (event.key === "Enter") {
			event.preventDefault();
			openSceneFromInput();
		}
	});
	byId("scene-reload").addEventListener("click", () => {
		if (state.scene) openScene(state.scene.path);
	});
	byId("scene-new-toggle").addEventListener("click", () => toggleSceneCreate());
	byId("scene-create-confirm").addEventListener("click", createSceneFromForm);
	byId("scene-create-cancel").addEventListener("click", () => toggleSceneCreate(false));
	for (const id of [
		"scene-new-path",
		"scene-new-name",
		"scene-new-platforms"
	]) byId(id).addEventListener("keydown", (event) => {
		if (event.key === "Enter") {
			event.preventDefault();
			createSceneFromForm();
		}
	});
	byId("scene-new-path").addEventListener("input", () => {
		const path = byId("scene-new-path").value.trim();
		const name = byId("scene-new-name");
		if (!name.value && path) name.value = (path.split("/").pop() || "").replace(/\.scene$/i, "");
	});
	byId("composer-locator").addEventListener("input", onComposerLocatorInput);
	byId("composer-locator").addEventListener("keydown", (event) => {
		if (event.key === "Enter") {
			event.preventDefault();
			previewComposer();
		}
	});
	byId("composer-row").addEventListener("input", (event) => {
		const composer = composerState();
		composer.row = event.target.value;
		composer.rowTouched = true;
		composer.prompt = null;
		invalidateComposerPreview();
		renderComposerRowState();
		renderComposerActions();
	});
	byId("composer-row").addEventListener("keydown", (event) => {
		if (event.key === "Enter") {
			event.preventDefault();
			previewComposer();
		}
	});
	byId("composer-row-new").addEventListener("click", () => setComposerRowMode("new"));
	byId("composer-row-existing").addEventListener("click", () => setComposerRowMode("existing"));
	byId("composer-row-filter").addEventListener("input", (event) => {
		composerState().existingFilter = event.target.value;
		renderComposerRows();
	});
	byId("composer-preview").addEventListener("click", previewComposer);
	byId("composer-commit").addEventListener("click", () => {
		if (state.edit) commitEdit(state.edit);
	});
	byId("composer-discard").addEventListener("click", discardComposerPreview);
	byId("composer").addEventListener("keydown", (event) => {
		if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) {
			event.preventDefault();
			if (state.edit) commitEdit(state.edit);
			else previewComposer();
		} else if (event.key === "Escape") {
			const composer = composerState();
			if (composer.prompt) {
				composer.prompt = null;
				composer.message = "";
				composer.messageTone = "";
				renderComposer();
			}
		}
	});
	byId("stage").addEventListener("pointerdown", stagePointerDown);
	byId("stage").addEventListener("pointermove", stagePointerMove);
	byId("stage").addEventListener("pointerup", stagePointerUp);
	byId("region-toggle").addEventListener("click", () => setVisualMode(!state.visualMode));
	byId("stage").addEventListener("pointercancel", () => {
		state.drag = null;
		if (state.visualRect) {
			state.visualRect = null;
			drawOverlay();
		}
		byId("stage").classList.remove("dragging");
	});
	byId("stage").addEventListener("pointerleave", () => setHover(0));
	byId("stage").addEventListener("wheel", stageWheel, { passive: false });
	byId("tap-selected").addEventListener("click", tapSelected);
	byId("scroll-up").addEventListener("click", () => sendScroll("up", 1));
	byId("scroll-down").addEventListener("click", () => sendScroll("down", 1));
	byId("scroll-left").addEventListener("click", () => sendScroll("left", 1));
	byId("scroll-right").addEventListener("click", () => sendScroll("right", 1));
	byId("send-key").addEventListener("click", () => sendKey(byId("key-select").value));
	byId("send-type").addEventListener("click", sendType);
	byId("type-text").addEventListener("keydown", (event) => {
		if (event.key === "Enter") {
			event.preventDefault();
			sendType();
		}
	});
	for (const button of document.querySelectorAll(".dpad button[data-key]")) button.addEventListener("click", () => sendKey(button.dataset.key));
	window.addEventListener("resize", drawOverlay);
	if (window.ResizeObserver) {
		const observer = new ResizeObserver(() => drawOverlay());
		observer.observe(byId("screenshot"));
		observer.observe(byId("stage"));
	}
	document.addEventListener("keydown", (event) => {
		if (state.ui.paletteOpen) {
			if (event.key === "Escape") {
				event.preventDefault();
				closePalette();
				return;
			}
			trapFocus(byId("palette"), event);
			return;
		}
		if (state.ui.shortcutsOpen) {
			if (trapFocus(byId("shortcuts"), event)) return;
			if (event.key === "Escape") {
				event.preventDefault();
				closeShortcuts();
			}
			return;
		}
		const key = event.key;
		if ((event.ctrlKey || event.metaKey) && key.toLowerCase() === "k") {
			event.preventDefault();
			openPalette();
			return;
		}
		if (key === "?") {
			event.preventDefault();
			openShortcuts();
			return;
		}
		const target = event.target;
		const tag = (target && target.tagName || "").toLowerCase();
		if (tag === "input" || tag === "select" || tag === "textarea" || tag === "button" || tag === "a") return;
		if (key === "/") {
			event.preventDefault();
			activatePanel("elements");
			byId("tree-filter").focus();
		} else if (key === "f" || key === "F") byId("freeze").click();
		else if (key === "Escape" && event.shiftKey) {
			event.preventDefault();
			clearTreeFilter();
		} else if (key === "Escape") {
			event.preventDefault();
			sendKey("back");
		} else if (event.ctrlKey && key === "Enter") {
			event.preventDefault();
			sendKey("ok");
		} else if (event.ctrlKey && [
			"ArrowUp",
			"ArrowDown",
			"ArrowLeft",
			"ArrowRight"
		].includes(key)) {
			event.preventDefault();
			sendKey(event.key.slice(5).toLowerCase());
		} else if (key === "ArrowDown" || key === "ArrowUp") {
			event.preventDefault();
			moveSelection(key === "ArrowDown" ? 1 : -1);
		} else if ((key === "Home" || key === "End") && state.rows.length) {
			event.preventDefault();
			const row = key === "Home" ? state.rows[0] : state.rows[state.rows.length - 1];
			if (row) {
				selectNode(row.node.id, { reveal: true });
				focusTreeRow(row.node.id);
			}
		} else if (key === "Enter" && state.selectedId) {
			event.preventDefault();
			toggleCollapsed(state.selectedId);
		}
	});
}
async function init() {
	bindUi();
	populateKeys(FALLBACK_KEYS);
	connectEvents();
	try {
		await Promise.all([
			refreshStatus(),
			refreshDevices(),
			refreshScenes(),
			refreshApps()
		]);
	} catch (error) {
		toast(error.message, true);
	}
	await refreshSnapshot();
	if (state.status && state.status.attached) loadScreenshot();
	state.statusTimer = setInterval(pollStatus, 2e3);
}
document.addEventListener("DOMContentLoaded", () => {
	init().catch((error) => toast(error.message, true));
});
