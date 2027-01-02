// \0rolldown/runtime.js
var e = Object.defineProperty, t = (t, n) => {
	let r = {};
	for (var i in t) e(r, i, {
		get: t[i],
		enumerable: !0
	});
	return n || e(r, Symbol.toStringTag, { value: "Module" }), r;
};
// node_modules/@vue/shared/dist/shared.esm-bundler.js
// @__NO_SIDE_EFFECTS__
function n(e) {
	let t = /* @__PURE__ */ Object.create(null);
	for (let n of e.split(",")) t[n] = 1;
	return (e) => e in t;
}
var r = {}, i = [], a = () => {}, o = () => !1, s = (e) => e.charCodeAt(0) === 111 && e.charCodeAt(1) === 110 && (e.charCodeAt(2) > 122 || e.charCodeAt(2) < 97), c = (e) => e.startsWith("onUpdate:"), l = Object.assign, u = (e, t) => {
	let n = e.indexOf(t);
	n > -1 && e.splice(n, 1);
}, d = Object.prototype.hasOwnProperty, f = (e, t) => d.call(e, t), p = Array.isArray, m = (e) => w(e) === "[object Map]", h = (e) => w(e) === "[object Set]", g = (e) => w(e) === "[object Date]", _ = (e) => w(e) === "[object RegExp]", v = (e) => typeof e == "function", y = (e) => typeof e == "string", b = (e) => typeof e == "symbol", x = (e) => typeof e == "object" && !!e, S = (e) => (x(e) || v(e)) && v(e.then) && v(e.catch), C = Object.prototype.toString, w = (e) => C.call(e), T = (e) => w(e).slice(8, -1), E = (e) => w(e) === "[object Object]", D = (e) => y(e) && e !== "NaN" && e[0] !== "-" && "" + parseInt(e, 10) === e, ee = /* @__PURE__ */ n(",key,ref,ref_for,ref_key,onVnodeBeforeMount,onVnodeMounted,onVnodeBeforeUpdate,onVnodeUpdated,onVnodeBeforeUnmount,onVnodeUnmounted"), te = (e) => {
	let t = /* @__PURE__ */ Object.create(null);
	return ((n) => t[n] || (t[n] = e(n)));
}, ne = /-\w/g, O = te((e) => e.replace(ne, (e) => e.slice(1).toUpperCase())), re = /\B([A-Z])/g, k = te((e) => e.replace(re, "-$1").toLowerCase()), ie = te((e) => e.charAt(0).toUpperCase() + e.slice(1)), ae = te((e) => e ? `on${ie(e)}` : ""), oe = (e, t) => !Object.is(e, t), se = (e, ...t) => {
	for (let n = 0; n < e.length; n++) e[n](...t);
}, ce = (e, t, n, r = !1) => {
	Object.defineProperty(e, t, {
		configurable: !0,
		enumerable: !1,
		writable: r,
		value: n
	});
}, le = (e) => {
	let t = parseFloat(e);
	return isNaN(t) ? e : t;
}, ue = (e) => {
	let t = y(e) ? Number(e) : NaN;
	return isNaN(t) ? e : t;
}, de, fe = () => de ||= typeof globalThis < "u" ? globalThis : typeof self < "u" ? self : typeof window < "u" ? window : typeof global < "u" ? global : {}, pe = /* @__PURE__ */ n("Infinity,undefined,NaN,isFinite,isNaN,parseFloat,parseInt,decodeURI,decodeURIComponent,encodeURI,encodeURIComponent,Math,Number,Date,Array,Object,Boolean,String,RegExp,Map,Set,JSON,Intl,BigInt,console,Error,Symbol");
function A(e) {
	if (p(e)) {
		let t = {};
		for (let n = 0; n < e.length; n++) {
			let r = e[n], i = y(r) ? _e(r) : A(r);
			if (i) for (let e in i) t[e] = i[e];
		}
		return t;
	}
	if (y(e) || x(e)) return e;
}
var me = /;(?![^(]*\))/g, he = /:([^]+)/, ge = /"(?:[^"\\]|\\[^])*"|'(?:[^'\\]|\\[^])*'|\\[^]|\/\*[^]*?\*\//g;
function _e(e) {
	let t = {};
	return e.replace(ge, (e) => e.startsWith("/*") ? "" : e).split(me).forEach((e) => {
		if (e) {
			let n = e.split(he);
			n.length > 1 && (t[n[0].trim()] = n[1].trim());
		}
	}), t;
}
function j(e) {
	let t = "";
	if (y(e)) t = e;
	else if (p(e)) for (let n = 0; n < e.length; n++) {
		let r = j(e[n]);
		r && (t += r + " ");
	}
	else if (x(e)) for (let n in e) e[n] && (t += n + " ");
	return t.trim();
}
function ve(e) {
	if (!e) return null;
	let { class: t, style: n } = e;
	return t && !y(t) && (e.class = j(t)), n && (e.style = A(n)), e;
}
var ye = /* @__PURE__ */ n("itemscope,allowfullscreen,formnovalidate,ismap,nomodule,novalidate,playsinline,readonly");
function be(e) {
	return !!e || e === "";
}
function xe(e, t, n) {
	if (e.length !== t.length) return !1;
	let r = !0;
	for (let i = 0; r && i < e.length; i++) r = Te(e[i], t[i], n);
	return r;
}
function Se(e, t, n) {
	if (e.size !== t.size) return !1;
	let r = Array.from(t), i = new Uint8Array(r.length);
	for (let t of e) {
		let e = -1;
		for (let a = 0; a < r.length; a++) if (!i[a] && Te(t, r[a], n)) {
			e = a;
			break;
		}
		if (e < 0) return !1;
		i[e] = 1;
	}
	return !0;
}
function Ce(e, t, n) {
	let r = m(e), i = m(t);
	if (r || i || (r = h(e), i = h(t), r || i)) return r && i ? Se(e, t, n) : !1;
	if (Object.keys(e).length !== Object.keys(t).length) return !1;
	for (let r in e) {
		let i = e.hasOwnProperty(r), a = t.hasOwnProperty(r);
		if (i && !a || !i && a || !Te(e[r], t[r], n)) return !1;
	}
	return String(e) === String(t);
}
function we(e, t, n, r) {
	n ||= [/* @__PURE__ */ new Map(), /* @__PURE__ */ new Map()];
	let [i, a] = n;
	if (i.has(e) || a.has(t)) return i.get(e) === t && a.get(t) === e;
	i.set(e, t), a.set(t, e);
	let o = r(e, t, n);
	return i.delete(e), a.delete(t), o;
}
function Te(e, t, n) {
	if (e === t) return !0;
	let r = g(e), i = g(t);
	return r || i ? r && i ? e.getTime() === t.getTime() : !1 : (r = b(e), i = b(t), r || i ? e === t : (r = p(e), i = p(t), r || i ? r && i ? we(e, t, n, xe) : !1 : (r = x(e), i = x(t), r || i ? !r || !i ? !1 : we(e, t, n, Ce) : String(e) === String(t))));
}
function Ee(e, t) {
	return e.findIndex((e) => Te(e, t));
}
var De = (e) => !!(e && e.__v_isRef === !0), M = (e) => y(e) ? e : e == null ? "" : p(e) || x(e) && (e.toString === C || !v(e.toString)) ? De(e) ? M(e.value) : JSON.stringify(e, Oe, 2) : String(e), Oe = (e, t) => De(t) ? Oe(e, t.value) : m(t) ? { [`Map(${t.size})`]: [...t.entries()].reduce((e, [t, n], r) => (e[ke(t, r) + " =>"] = n, e), {}) } : h(t) ? { [`Set(${t.size})`]: [...t.values()].map((e) => ke(e)) } : b(t) ? ke(t) : x(t) && !p(t) && !E(t) ? String(t) : t, ke = (e, t = "") => b(e) ? `Symbol(${e.description ?? t})` : e;
function Ae(e) {
	return e == null ? "initial" : typeof e == "string" ? e === "" ? " " : e : String(e);
}
// node_modules/@vue/reactivity/dist/reactivity.esm-bundler.js
var je, Me = class {
	constructor(e = !1) {
		this.detached = e, this._active = !0, this._on = 0, this.effects = [], this.cleanups = [], this._isPaused = !1, this._warnOnRun = !0, this.__v_skip = !0, !e && je && (je.active ? (this.parent = je, this.index = (je.scopes || (je.scopes = [])).push(this) - 1) : (this._active = !1, this._warnOnRun = !1));
	}
	get active() {
		return this._active;
	}
	pause() {
		if (this._active) {
			this._isPaused = !0;
			let e, t;
			if (this.scopes) {
				let n = this.scopes.slice();
				for (e = 0, t = n.length; e < t; e++) n[e].pause();
			}
			for (e = 0, t = this.effects.length; e < t; e++) this.effects[e].pause();
		}
	}
	resume() {
		if (this._active && this._isPaused) {
			this._isPaused = !1;
			let e, t;
			if (this.scopes) {
				let n = this.scopes.slice();
				for (e = 0, t = n.length; e < t; e++) n[e].resume();
			}
			let n = this.effects.slice();
			for (e = 0, t = n.length; e < t; e++) n[e].resume();
		}
	}
	run(e) {
		if (this._active) {
			let t = je;
			try {
				return je = this, e();
			} finally {
				je = t;
			}
		}
	}
	on() {
		++this._on === 1 && (this.prevScope = je, je = this);
	}
	off() {
		if (this._on > 0 && --this._on === 0) {
			if (je === this) je = this.prevScope;
			else {
				let e = je;
				for (; e;) {
					if (e.prevScope === this) {
						e.prevScope = this.prevScope;
						break;
					}
					e = e.prevScope;
				}
			}
			this.prevScope = void 0;
		}
	}
	stop(e) {
		if (this._active) {
			this._active = !1;
			let t, n;
			for (t = 0, n = this.effects.length; t < n; t++) this.effects[t].stop();
			for (this.effects.length = 0, t = 0, n = this.cleanups.length; t < n; t++) this.cleanups[t]();
			if (this.cleanups.length = 0, this.scopes) {
				let e = this.scopes.slice();
				for (t = 0, n = e.length; t < n; t++) e[t].stop(!0);
				this.scopes.length = 0;
			}
			if (!this.detached && this.parent && !e) {
				let e = this.parent.scopes.pop();
				e && e !== this && (this.parent.scopes[this.index] = e, e.index = this.index);
			}
			this.parent = void 0;
		}
	}
};
function Ne(e) {
	return new Me(e);
}
function Pe() {
	return je;
}
function Fe(e, t = !1) {
	je && je.cleanups.push(e);
}
var Ie, Le = /* @__PURE__ */ new WeakSet(), Re = class {
	constructor(e) {
		this.fn = e, this.deps = void 0, this.depsTail = void 0, this.flags = 5, this.next = void 0, this.cleanup = void 0, this.scheduler = void 0, je && (je.active ? je.effects.push(this) : this.flags &= -2);
	}
	pause() {
		this.flags |= 64;
	}
	resume() {
		this.flags & 64 && (this.flags &= -65, Le.has(this) && (Le.delete(this), this.trigger()));
	}
	notify() {
		this.flags & 2 && !(this.flags & 32) || this.flags & 8 || He(this);
	}
	run() {
		if (!(this.flags & 1)) return this.fn();
		this.flags |= 2, rt(this), Ge(this);
		let e = Ie, t = $e;
		Ie = this, $e = !0;
		try {
			return this.fn();
		} finally {
			Ke(this), Ie = e, $e = t, this.flags &= -3;
		}
	}
	stop() {
		if (this.flags & 1) {
			for (let e = this.deps; e; e = e.nextDep) Ye(e);
			this.deps = this.depsTail = void 0, rt(this), this.onStop && this.onStop(), this.flags &= -2;
		}
	}
	trigger() {
		this.flags & 64 ? Le.add(this) : this.scheduler ? this.scheduler() : this.runIfDirty();
	}
	runIfDirty() {
		qe(this) && this.run();
	}
	get dirty() {
		return qe(this);
	}
}, ze = 0, Be, Ve;
function He(e, t = !1) {
	e.flags |= 8, t ? (e.next = Ve, Ve = e) : (e.next = Be, Be = e);
}
function Ue() {
	ze++;
}
function We() {
	if (--ze > 0) return;
	if (Ve) {
		let e = Ve;
		for (Ve = void 0; e;) {
			let t = e.next;
			e.next = void 0, e.flags &= -9, e = t;
		}
	}
	let e;
	for (; Be;) {
		let t = Be;
		for (Be = void 0; t;) {
			let n = t.next;
			if (t.next = void 0, t.flags &= -9, t.flags & 1) try {
				t.trigger();
			} catch (t) {
				e ||= t;
			}
			t = n;
		}
	}
	if (e) throw e;
}
function Ge(e) {
	for (let t = e.deps; t; t = t.nextDep) t.version = -1, t.prevActiveLink = t.dep.activeLink, t.dep.activeLink = t;
}
function Ke(e) {
	let t, n = e.depsTail, r = n;
	for (; r;) {
		let e = r.prevDep;
		r.version === -1 ? (r === n && (n = e), Ye(r), Xe(r)) : t = r, r.dep.activeLink = r.prevActiveLink, r.prevActiveLink = void 0, r = e;
	}
	e.deps = t, e.depsTail = n;
}
function qe(e) {
	for (let t = e.deps; t; t = t.nextDep) if (t.dep.version !== t.version || t.dep.computed && (Je(t.dep.computed) || t.dep.version !== t.version)) return !0;
	return !!e._dirty;
}
function Je(e) {
	if (e.flags & 4 && !(e.flags & 16) || (e.flags &= -17, e.globalVersion === it) || (e.globalVersion = it, !e.isSSR && e.flags & 128 && (!e.deps && !e._dirty || !qe(e)))) return;
	e.flags |= 2;
	let t = e.dep, n = Ie, r = $e;
	Ie = e, $e = !0;
	try {
		Ge(e);
		let n = e.fn(e._value);
		(t.version === 0 || oe(n, e._value)) && (e.flags |= 128, e._value = n, t.version++);
	} catch (e) {
		throw t.version++, e;
	} finally {
		Ie = n, $e = r, Ke(e), e.flags &= -3;
	}
}
function Ye(e, t = !1) {
	let { dep: n, prevSub: r, nextSub: i } = e;
	if (r && (r.nextSub = i, e.prevSub = void 0), i && (i.prevSub = r, e.nextSub = void 0), n.subs === e && (n.subs = r, !r && n.computed)) {
		n.computed.flags &= -5;
		for (let e = n.computed.deps; e; e = e.nextDep) Ye(e, !0);
	}
	!t && !--n.sc && n.map && n.map.delete(n.key);
}
function Xe(e) {
	let { prevDep: t, nextDep: n } = e;
	t && (t.nextDep = n, e.prevDep = void 0), n && (n.prevDep = t, e.nextDep = void 0);
}
function Ze(e, t) {
	e.effect instanceof Re && (e = e.effect.fn);
	let n = new Re(e);
	t && l(n, t);
	try {
		n.run();
	} catch (e) {
		throw n.stop(), e;
	}
	let r = n.run.bind(n);
	return r.effect = n, r;
}
function Qe(e) {
	e.effect.stop();
}
var $e = !0, et = [];
function tt() {
	et.push($e), $e = !1;
}
function nt() {
	let e = et.pop();
	$e = e === void 0 || e;
}
function rt(e) {
	let { cleanup: t } = e;
	if (e.cleanup = void 0, t) {
		let e = Ie;
		Ie = void 0;
		try {
			t();
		} finally {
			Ie = e;
		}
	}
}
var it = 0, at = class {
	constructor(e, t) {
		this.sub = e, this.dep = t, this.version = t.version, this.nextDep = this.prevDep = this.nextSub = this.prevSub = this.prevActiveLink = void 0;
	}
}, ot = class {
	constructor(e) {
		this.computed = e, this.version = 0, this.activeLink = void 0, this.subs = void 0, this.map = void 0, this.key = void 0, this.sc = 0, this.__v_skip = !0;
	}
	track(e) {
		if (!Ie || !$e || Ie === this.computed) return;
		let t = this.activeLink;
		if (t === void 0 || t.sub !== Ie) t = this.activeLink = new at(Ie, this), Ie.deps ? (t.prevDep = Ie.depsTail, Ie.depsTail.nextDep = t, Ie.depsTail = t) : Ie.deps = Ie.depsTail = t, st(t);
		else if (t.version === -1 && (t.version = this.version, t.nextDep)) {
			let e = t.nextDep;
			e.prevDep = t.prevDep, t.prevDep && (t.prevDep.nextDep = e), t.prevDep = Ie.depsTail, t.nextDep = void 0, Ie.depsTail.nextDep = t, Ie.depsTail = t, Ie.deps === t && (Ie.deps = e);
		}
		return t;
	}
	trigger(e) {
		this.version++, it++, this.notify(e);
	}
	notify(e) {
		Ue();
		try {
			for (let e = this.subs; e; e = e.prevSub) e.sub.notify() && e.sub.dep.notify();
		} finally {
			We();
		}
	}
};
function st(e) {
	if (e.dep.sc++, e.sub.flags & 4) {
		let t = e.dep.computed;
		if (t && !e.dep.subs) {
			t.flags |= 20;
			for (let e = t.deps; e; e = e.nextDep) st(e);
		}
		let n = e.dep.subs;
		n !== e && (e.prevSub = n, n && (n.nextSub = e)), e.dep.subs = e;
	}
}
var ct = /* @__PURE__ */ new WeakMap(), lt = /* @__PURE__ */ Symbol(""), ut = /* @__PURE__ */ Symbol(""), dt = /* @__PURE__ */ Symbol("");
function ft(e, t, n) {
	if ($e && Ie) {
		let t = ct.get(e);
		t || ct.set(e, t = /* @__PURE__ */ new Map());
		let r = t.get(n);
		r || (t.set(n, r = new ot()), r.map = t, r.key = n), r.track();
	}
}
function pt(e, t, n, r, i, a) {
	let o = ct.get(e);
	if (!o) {
		it++;
		return;
	}
	let s = (e) => {
		e && e.trigger();
	};
	if (Ue(), t === "clear") o.forEach(s);
	else {
		let i = p(e), a = i && D(n);
		if (i && n === "length") {
			let e = Number(r);
			o.forEach((t, n) => {
				(n === "length" || n === dt || !b(n) && n >= e) && s(t);
			});
		} else switch ((n !== void 0 || o.has(void 0)) && s(o.get(n)), a && s(o.get(dt)), t) {
			case "add":
				i ? a && s(o.get("length")) : (s(o.get(lt)), m(e) && s(o.get(ut)));
				break;
			case "delete":
				i || (s(o.get(lt)), m(e) && s(o.get(ut)));
				break;
			case "set": m(e) && s(o.get(lt));
		}
	}
	We();
}
function mt(e, t) {
	let n = ct.get(e);
	return n && n.get(t);
}
function ht(e) {
	let t = /* @__PURE__ */ sn(e);
	return t === e || (ft(t, "iterate", dt), /* @__PURE__ */ an(e)) ? t : /* @__PURE__ */ rn(e) ? /* @__PURE__ */ nn(e) ? t.map((e) => un(ln(e))) : t.map(un) : t.map(ln);
}
function gt(e) {
	return ft(e = /* @__PURE__ */ sn(e), "iterate", dt), e;
}
function _t(e, t) {
	return /* @__PURE__ */ rn(e) ? un(/* @__PURE__ */ nn(e) ? ln(t) : t) : ln(t);
}
var vt = {
	__proto__: null,
	[Symbol.iterator]() {
		return yt(this, Symbol.iterator, (e) => _t(this, e));
	},
	concat(...e) {
		return ht(this).concat(...e.map((e) => p(e) ? ht(e) : e));
	},
	entries() {
		return yt(this, "entries", (e) => (e[1] = _t(this, e[1]), e));
	},
	every(e, t) {
		return St(this, "every", e, t, void 0, arguments);
	},
	filter(e, t) {
		return St(this, "filter", e, t, (e) => e.map((e) => _t(this, e)), arguments);
	},
	find(e, t) {
		return St(this, "find", e, t, (e) => _t(this, e), arguments);
	},
	findIndex(e, t) {
		return St(this, "findIndex", e, t, void 0, arguments);
	},
	findLast(e, t) {
		return St(this, "findLast", e, t, (e) => _t(this, e), arguments);
	},
	findLastIndex(e, t) {
		return St(this, "findLastIndex", e, t, void 0, arguments);
	},
	forEach(e, t) {
		return St(this, "forEach", e, t, void 0, arguments);
	},
	includes(...e) {
		return wt(this, "includes", e);
	},
	indexOf(...e) {
		return wt(this, "indexOf", e);
	},
	join(e) {
		return ht(this).join(e);
	},
	lastIndexOf(...e) {
		return wt(this, "lastIndexOf", e);
	},
	map(e, t) {
		return St(this, "map", e, t, void 0, arguments);
	},
	pop() {
		return Tt(this, "pop");
	},
	push(...e) {
		return Tt(this, "push", e);
	},
	reduce(e, ...t) {
		return Ct(this, "reduce", e, t);
	},
	reduceRight(e, ...t) {
		return Ct(this, "reduceRight", e, t);
	},
	shift() {
		return Tt(this, "shift");
	},
	some(e, t) {
		return St(this, "some", e, t, void 0, arguments);
	},
	splice(...e) {
		return Tt(this, "splice", e);
	},
	toReversed() {
		return ht(this).toReversed();
	},
	toSorted(e) {
		return ht(this).toSorted(e);
	},
	toSpliced(...e) {
		return ht(this).toSpliced(...e);
	},
	unshift(...e) {
		return Tt(this, "unshift", e);
	},
	values() {
		return yt(this, "values", (e) => _t(this, e));
	}
};
function yt(e, t, n) {
	let r = gt(e), i = r[t], a = i.call(r);
	if (r !== e && !/* @__PURE__ */ an(e)) {
		if (a[Symbol.toStringTag] === "Array Iterator") {
			let e = Object.create(Object.getPrototypeOf(a));
			return e.next = () => bt(a.next(), n), i !== xt[t] && Object.defineProperties(e, {
				return: { get() {
					let e = a.return;
					return typeof e == "function" ? e.bind(a) : e;
				} },
				throw: { get() {
					let e = a.throw;
					return typeof e == "function" ? e.bind(a) : e;
				} }
			}), e;
		}
		a._next = a.next, a.next = () => bt(a._next(), n);
	}
	return a;
}
function bt(e, t) {
	return e.done || (e.value = t(e.value)), e;
}
var xt = Array.prototype;
function St(e, t, n, r, i, a) {
	let o = gt(e), s = o !== e && !/* @__PURE__ */ an(e), c = o[t];
	if (c !== xt[t]) {
		let t = c.apply(e, a);
		return s ? ln(t) : t;
	}
	let l = n;
	o !== e && (s ? l = function(t, r) {
		return n.call(this, _t(e, t), r, e);
	} : n.length > 2 && (l = function(t, r) {
		return n.call(this, t, r, e);
	}));
	let u = c.call(o, l, r);
	return s && i ? i(u) : u;
}
function Ct(e, t, n, r) {
	let i = gt(e), a = i !== e && !/* @__PURE__ */ an(e), o = n, s = !1;
	i !== e && (a ? (s = r.length === 0, o = function(t, r, i) {
		return s && (s = !1, t = _t(e, t)), n.call(this, t, _t(e, r), i, e);
	}) : n.length > 3 && (o = function(t, r, i) {
		return n.call(this, t, r, i, e);
	}));
	let c = i[t](o, ...r);
	return s ? _t(e, c) : c;
}
function wt(e, t, n) {
	let r = /* @__PURE__ */ sn(e);
	ft(r, "iterate", dt);
	let i = r[t](...n);
	return (i === -1 || i === !1) && /* @__PURE__ */ on(n[0]) ? (n[0] = /* @__PURE__ */ sn(n[0]), r[t](...n)) : i;
}
function Tt(e, t, n = []) {
	tt(), Ue();
	let r = (/* @__PURE__ */ sn(e))[t].apply(e, n);
	return We(), nt(), r;
}
var Et = /* @__PURE__ */ n("__proto__,__v_isRef,__isVue"), Dt = new Set(/* @__PURE__ */ Object.getOwnPropertyNames(Symbol).filter((e) => e !== "arguments" && e !== "caller").map((e) => Symbol[e]).filter(b));
function Ot(e) {
	b(e) || (e = String(e));
	let t = /* @__PURE__ */ sn(this);
	return ft(t, "has", e), t.hasOwnProperty(e);
}
var kt = class {
	constructor(e = !1, t = !1) {
		this._isReadonly = e, this._isShallow = t;
	}
	get(e, t, n) {
		if (t === "__v_skip") return e.__v_skip;
		let r = this._isReadonly, i = this._isShallow;
		if (t === "__v_isReactive") return !r;
		if (t === "__v_isReadonly") return r;
		if (t === "__v_isShallow") return i;
		if (t === "__v_raw") return n === (r ? i ? Yt : Jt : i ? qt : Kt).get(e) || Object.getPrototypeOf(e) === Object.getPrototypeOf(n) ? e : void 0;
		let a = p(e);
		if (!r) {
			let e;
			if (a && (e = vt[t])) return e;
			if (t === "hasOwnProperty") return Ot;
		}
		let o = Reflect.get(e, t, /* @__PURE__ */ dn(e) ? e : n);
		if ((b(t) ? Dt.has(t) : Et(t)) || (r || ft(e, "get", t), i)) return o;
		if (/* @__PURE__ */ dn(o)) {
			let e = a && D(t) ? o : o.value;
			return r && x(e) ? /* @__PURE__ */ $t(e) : e;
		}
		return x(o) ? r ? /* @__PURE__ */ $t(o) : /* @__PURE__ */ Zt(o) : o;
	}
}, At = class extends kt {
	constructor(e = !1) {
		super(!1, e);
	}
	set(e, t, n, r) {
		let i = e[t], a = p(e) && D(t);
		if (!this._isShallow) {
			let e = /* @__PURE__ */ rn(i);
			if (!/* @__PURE__ */ an(n) && !/* @__PURE__ */ rn(n) && (i = /* @__PURE__ */ sn(i), n = /* @__PURE__ */ sn(n)), !a && /* @__PURE__ */ dn(i) && !/* @__PURE__ */ dn(n)) return e || (i.value = n), !0;
		}
		let o = a ? Number(t) < e.length : f(e, t), s = Reflect.set(e, t, n, /* @__PURE__ */ dn(e) ? e : r);
		return e === /* @__PURE__ */ sn(r) && s && (o ? oe(n, i) && pt(e, "set", t, n, i) : pt(e, "add", t, n)), s;
	}
	deleteProperty(e, t) {
		let n = f(e, t), r = e[t], i = Reflect.deleteProperty(e, t);
		return i && n && pt(e, "delete", t, void 0, r), i;
	}
	has(e, t) {
		let n = Reflect.has(e, t);
		return b(t) && Dt.has(t) || ft(e, "has", t), n;
	}
	ownKeys(e) {
		return ft(e, "iterate", p(e) ? "length" : lt), Reflect.ownKeys(e);
	}
}, jt = class extends kt {
	constructor(e = !1) {
		super(!0, e);
	}
	set(e, t) {
		return !0;
	}
	deleteProperty(e, t) {
		return !0;
	}
}, Mt = /* @__PURE__ */ new At(), Nt = /* @__PURE__ */ new jt(), Pt = /* @__PURE__ */ new At(!0), Ft = /* @__PURE__ */ new jt(!0), It = (e) => e, Lt = (e) => Reflect.getPrototypeOf(e);
function Rt(e, t, n) {
	return function(...r) {
		let i = this.__v_raw, a = /* @__PURE__ */ sn(i), o = m(a), s = e === "entries" || e === Symbol.iterator && o, c = e === "keys" && o, u = i[e](...r), d = n ? It : t ? un : ln;
		return !t && ft(a, "iterate", c ? ut : lt), l(Object.create(u), { next() {
			let { value: e, done: t } = u.next();
			return t ? {
				value: e,
				done: t
			} : {
				value: s ? [d(e[0]), d(e[1])] : d(e),
				done: t
			};
		} });
	};
}
function zt(e) {
	return function(...t) {
		return e === "delete" ? !1 : e === "clear" ? void 0 : this;
	};
}
function Bt(e, t) {
	let n = {
		get(n) {
			let r = this.__v_raw, i = /* @__PURE__ */ sn(r), a = /* @__PURE__ */ sn(n);
			e || (oe(n, a) && ft(i, "get", n), ft(i, "get", a));
			let { has: o } = Lt(i), s = t ? It : e ? un : ln;
			if (o.call(i, n)) return s(r.get(n));
			if (o.call(i, a)) return s(r.get(a));
			r !== i && r.get(n);
		},
		get size() {
			let t = this.__v_raw;
			return !e && ft(/* @__PURE__ */ sn(t), "iterate", lt), t.size;
		},
		has(t) {
			let n = this.__v_raw, r = /* @__PURE__ */ sn(n), i = /* @__PURE__ */ sn(t);
			return e || (oe(t, i) && ft(r, "has", t), ft(r, "has", i)), t === i ? n.has(t) : n.has(t) || n.has(i);
		},
		forEach(n, r) {
			let i = this, a = i.__v_raw, o = /* @__PURE__ */ sn(a), s = t ? It : e ? un : ln;
			return !e && ft(o, "iterate", lt), a.forEach((e, t) => n.call(r, s(e), s(t), i));
		}
	};
	return l(n, e ? {
		add: zt("add"),
		set: zt("set"),
		delete: zt("delete"),
		clear: zt("clear")
	} : {
		add(e) {
			let n = /* @__PURE__ */ sn(this), r = Lt(n), i = /* @__PURE__ */ sn(e), a = !t && !/* @__PURE__ */ an(e) && !/* @__PURE__ */ rn(e) ? i : e;
			return r.has.call(n, a) || oe(e, a) && r.has.call(n, e) || oe(i, a) && r.has.call(n, i) || (n.add(a), pt(n, "add", a, a)), this;
		},
		set(e, n) {
			t || /* @__PURE__ */ an(n) || /* @__PURE__ */ rn(n) || (n = /* @__PURE__ */ sn(n));
			let r = /* @__PURE__ */ sn(this), { has: i, get: a } = Lt(r), o = i.call(r, e);
			o ||= (e = /* @__PURE__ */ sn(e), i.call(r, e));
			let s = a.call(r, e);
			return r.set(e, n), o ? oe(n, s) && pt(r, "set", e, n, s) : pt(r, "add", e, n), this;
		},
		delete(e) {
			let t = /* @__PURE__ */ sn(this), { has: n, get: r } = Lt(t), i = n.call(t, e);
			i ||= (e = /* @__PURE__ */ sn(e), n.call(t, e));
			let a = r ? r.call(t, e) : void 0, o = t.delete(e);
			return i && pt(t, "delete", e, void 0, a), o;
		},
		clear() {
			let e = /* @__PURE__ */ sn(this), t = e.size !== 0, n = e.clear();
			return t && pt(e, "clear", void 0, void 0, void 0), n;
		}
	}), [
		"keys",
		"values",
		"entries",
		Symbol.iterator
	].forEach((r) => {
		n[r] = Rt(r, e, t);
	}), n;
}
function Vt(e, t) {
	let n = Bt(e, t);
	return (r, i, a) => i === "__v_isReactive" ? !e : i === "__v_isReadonly" ? e : i === "__v_isShallow" ? t : i === "__v_raw" ? r : Reflect.get(f(n, i) && i in r ? n : r, i, a);
}
var Ht = { get: /* @__PURE__ */ Vt(!1, !1) }, Ut = { get: /* @__PURE__ */ Vt(!1, !0) }, Wt = { get: /* @__PURE__ */ Vt(!0, !1) }, Gt = { get: /* @__PURE__ */ Vt(!0, !0) }, Kt = /* @__PURE__ */ new WeakMap(), qt = /* @__PURE__ */ new WeakMap(), Jt = /* @__PURE__ */ new WeakMap(), Yt = /* @__PURE__ */ new WeakMap();
function Xt(e) {
	switch (e) {
		case "Object":
		case "Array": return 1;
		case "Map":
		case "Set":
		case "WeakMap":
		case "WeakSet": return 2;
		default: return 0;
	}
}
// @__NO_SIDE_EFFECTS__
function Zt(e) {
	return /* @__PURE__ */ rn(e) ? e : tn(e, !1, Mt, Ht, Kt);
}
// @__NO_SIDE_EFFECTS__
function Qt(e) {
	return tn(e, !1, Pt, Ut, qt);
}
// @__NO_SIDE_EFFECTS__
function $t(e) {
	return tn(e, !0, Nt, Wt, Jt);
}
// @__NO_SIDE_EFFECTS__
function en(e) {
	return tn(e, !0, Ft, Gt, Yt);
}
function tn(e, t, n, r, i) {
	if (!x(e) || e.__v_raw && !(t && e.__v_isReactive) || e.__v_skip || !Object.isExtensible(e)) return e;
	let a = i.get(e);
	if (a) return a;
	let o = Xt(T(e));
	if (o === 0) return e;
	let s = new Proxy(e, o === 2 ? r : n);
	return i.set(e, s), s;
}
// @__NO_SIDE_EFFECTS__
function nn(e) {
	return /* @__PURE__ */ rn(e) ? /* @__PURE__ */ nn(e.__v_raw) : !!(e && e.__v_isReactive);
}
// @__NO_SIDE_EFFECTS__
function rn(e) {
	return !!(e && e.__v_isReadonly);
}
// @__NO_SIDE_EFFECTS__
function an(e) {
	return !!(e && e.__v_isShallow);
}
// @__NO_SIDE_EFFECTS__
function on(e) {
	return e ? !!e.__v_raw : !1;
}
// @__NO_SIDE_EFFECTS__
function sn(e) {
	let t = e && e.__v_raw;
	return t ? /* @__PURE__ */ sn(t) : e;
}
function cn(e) {
	return !f(e, "__v_skip") && Object.isExtensible(e) && ce(e, "__v_skip", !0), e;
}
var ln = (e) => x(e) ? /* @__PURE__ */ Zt(e) : e, un = (e) => x(e) ? /* @__PURE__ */ $t(e) : e;
// @__NO_SIDE_EFFECTS__
function dn(e) {
	return e ? e.__v_isRef === !0 : !1;
}
// @__NO_SIDE_EFFECTS__
function N(e) {
	return fn(e, !1);
}
// @__NO_SIDE_EFFECTS__
function P(e) {
	return fn(e, !0);
}
function fn(e, t) {
	return /* @__PURE__ */ dn(e) ? e : new pn(e, t);
}
var pn = class {
	constructor(e, t) {
		this.dep = new ot(), this.__v_isRef = !0, this.__v_isShallow = !1, this._rawValue = t ? e : /* @__PURE__ */ sn(e), this._value = t ? e : ln(e), this.__v_isShallow = t;
	}
	get value() {
		return this.dep.track(), this._value;
	}
	set value(e) {
		let t = this._rawValue, n = this.__v_isShallow || /* @__PURE__ */ an(e) || /* @__PURE__ */ rn(e);
		e = n ? e : /* @__PURE__ */ sn(e), oe(e, t) && (this._rawValue = e, this._value = n ? e : ln(e), this.dep.trigger());
	}
};
function mn(e) {
	e.dep && e.dep.trigger();
}
function F(e) {
	return /* @__PURE__ */ dn(e) ? e.value : e;
}
function I(e) {
	return v(e) ? e() : F(e);
}
var hn = {
	get: (e, t, n) => t === "__v_raw" ? e : F(Reflect.get(e, t, n)),
	set: (e, t, n, r) => {
		let i = e[t];
		return /* @__PURE__ */ dn(i) && !/* @__PURE__ */ dn(n) ? (i.value = n, !0) : Reflect.set(e, t, n, r);
	}
};
function gn(e) {
	return /* @__PURE__ */ nn(e) ? e : new Proxy(e, hn);
}
var _n = class {
	constructor(e) {
		this.__v_isRef = !0, this._value = void 0;
		let t = this.dep = new ot(), { get: n, set: r } = e(t.track.bind(t), t.trigger.bind(t));
		this._get = n, this._set = r;
	}
	get value() {
		return this._value = this._get();
	}
	set value(e) {
		this._set(e);
	}
};
function vn(e) {
	return new _n(e);
}
// @__NO_SIDE_EFFECTS__
function yn(e) {
	let t = p(e) ? Array(e.length) : {};
	for (let n in e) t[n] = Sn(e, n);
	return t;
}
var bn = class {
	constructor(e, t, n) {
		this._object = e, this._defaultValue = n, this.__v_isRef = !0, this._value = void 0, this._key = b(t) ? t : String(t), this._raw = /* @__PURE__ */ sn(e);
		let r = !0, i = e;
		if (!p(e) || b(this._key) || !D(this._key)) do
			r = !/* @__PURE__ */ on(i) || /* @__PURE__ */ an(i);
		while (r && (i = i.__v_raw));
		this._shallow = r;
	}
	get value() {
		let e = this._object[this._key];
		return this._shallow && (e = F(e)), this._value = e === void 0 ? this._defaultValue : e;
	}
	set value(e) {
		if (this._shallow && /* @__PURE__ */ dn(this._raw[this._key])) {
			let t = this._object[this._key];
			if (/* @__PURE__ */ dn(t)) {
				t.value = e;
				return;
			}
		}
		this._object[this._key] = e;
	}
	get dep() {
		return mt(this._raw, this._key);
	}
}, xn = class {
	constructor(e) {
		this._getter = e, this.__v_isRef = !0, this.__v_isReadonly = !0, this._value = void 0;
	}
	get value() {
		return this._value = this._getter();
	}
};
// @__NO_SIDE_EFFECTS__
function L(e, t, n) {
	return /* @__PURE__ */ dn(e) ? e : v(e) ? new xn(e) : x(e) && arguments.length > 1 ? Sn(e, t, n) : /* @__PURE__ */ N(e);
}
function Sn(e, t, n) {
	return new bn(e, t, n);
}
var Cn = class {
	constructor(e, t, n) {
		this.fn = e, this.setter = t, this._value = void 0, this.dep = new ot(this), this.__v_isRef = !0, this.deps = void 0, this.depsTail = void 0, this.flags = 16, this.globalVersion = it - 1, this.next = void 0, this.effect = this, this.__v_isReadonly = !t, this.isSSR = n;
	}
	notify() {
		if (this.flags |= 16, !(this.flags & 8) && Ie !== this) return He(this, !0), !0;
	}
	get value() {
		let e = this.dep.track();
		return Je(this), e && (e.version = this.dep.version), this._value;
	}
	set value(e) {
		this.setter && this.setter(e);
	}
};
// @__NO_SIDE_EFFECTS__
function wn(e, t, n = !1) {
	let r, i;
	return v(e) ? r = e : (r = e.get, i = e.set), new Cn(r, i, n);
}
var Tn = {
	GET: "get",
	HAS: "has",
	ITERATE: "iterate"
}, En = {
	SET: "set",
	ADD: "add",
	DELETE: "delete",
	CLEAR: "clear"
}, Dn = {}, On = /* @__PURE__ */ new WeakMap(), kn = void 0;
function An() {
	return kn;
}
function jn(e, t = !1, n = kn) {
	if (n) {
		let t = On.get(n);
		t || On.set(n, t = []), t.push(e);
	}
}
function Mn(e, t, n = r) {
	let { immediate: i, deep: o, once: s, scheduler: c, augmentJob: l, call: d } = n, f = (e) => o ? e : /* @__PURE__ */ an(e) || o === !1 || o === 0 ? Nn(e, 1) : Nn(e), m, h, g, _, y = !1, b = !1;
	if (/* @__PURE__ */ dn(e) ? (h = () => e.value, y = /* @__PURE__ */ an(e)) : /* @__PURE__ */ nn(e) ? (h = () => f(e), y = !0) : p(e) ? (b = !0, y = e.some((e) => /* @__PURE__ */ nn(e) || /* @__PURE__ */ an(e)), h = () => e.map((e) => {
		if (/* @__PURE__ */ dn(e)) return e.value;
		if (/* @__PURE__ */ nn(e)) return f(e);
		if (v(e)) return d ? d(e, 2) : e();
	})) : h = v(e) ? t ? d ? () => d(e, 2) : e : () => {
		if (g) {
			tt();
			try {
				g();
			} finally {
				nt();
			}
		}
		let t = kn;
		kn = m;
		try {
			return d ? d(e, 3, [_]) : e(_);
		} finally {
			kn = t;
		}
	} : a, t && o) {
		let e = h, t = o === !0 ? Infinity : o;
		h = () => Nn(e(), t);
	}
	let x = Pe(), S = () => {
		m.stop(), x && x.active && u(x.effects, m);
	};
	if (s && t) {
		let e = t;
		t = (...t) => {
			try {
				return e(...t);
			} finally {
				S();
			}
		};
	}
	let C = b ? Array(e.length).fill(Dn) : Dn, w = (e) => {
		if (m.flags & 1 && (m.dirty || e)) {
			if (t) {
				let n = m.run();
				if (e || o || y || (b ? n.some((e, t) => oe(e, C[t])) : oe(n, C))) {
					let e = kn;
					tt();
					try {
						g && g(), kn = m;
						let e = [
							n,
							C === Dn ? void 0 : b && C[0] === Dn ? [] : C,
							_
						];
						C = n, d ? d(t, 3, e) : t(...e);
					} finally {
						kn = e, nt();
					}
				}
			} else m.run();
		}
	};
	return l && l(w), m = new Re(h), m.scheduler = c ? () => c(w, !1) : w, _ = (e) => jn(e, !1, m), g = m.onStop = () => {
		let e = On.get(m);
		if (e) {
			if (d) d(e, 4);
			else for (let t of e) t();
			On.delete(m);
		}
	}, t ? i ? w(!0) : C = m.run() : c ? c(w.bind(null, !0), !0) : m.run(), S.pause = m.pause.bind(m), S.resume = m.resume.bind(m), S.stop = S, S;
}
function Nn(e, t = Infinity, n) {
	if (t <= 0 || !x(e) || e.__v_skip || (n ||= /* @__PURE__ */ new Map(), (n.get(e) || 0) >= t)) return e;
	if (n.set(e, t), t--, /* @__PURE__ */ dn(e)) Nn(e.value, t, n);
	else if (p(e)) for (let r = 0; r < e.length; r++) Nn(e[r], t, n);
	else if (h(e) || m(e)) e.forEach((e) => {
		Nn(e, t, n);
	});
	else if (E(e)) {
		for (let r in e) Nn(e[r], t, n);
		for (let r of Object.getOwnPropertySymbols(e)) Object.prototype.propertyIsEnumerable.call(e, r) && Nn(e[r], t, n);
	}
	return e;
}
// node_modules/@vue/runtime-core/dist/runtime-core.esm-bundler.js
var Pn = [];
function Fn(e) {
	Pn.push(e);
}
function In() {
	Pn.pop();
}
function Ln(e, t) {}
var Rn = {
	SETUP_FUNCTION: 0,
	0: "SETUP_FUNCTION",
	RENDER_FUNCTION: 1,
	1: "RENDER_FUNCTION",
	NATIVE_EVENT_HANDLER: 5,
	5: "NATIVE_EVENT_HANDLER",
	COMPONENT_EVENT_HANDLER: 6,
	6: "COMPONENT_EVENT_HANDLER",
	VNODE_HOOK: 7,
	7: "VNODE_HOOK",
	DIRECTIVE_HOOK: 8,
	8: "DIRECTIVE_HOOK",
	TRANSITION_HOOK: 9,
	9: "TRANSITION_HOOK",
	APP_ERROR_HANDLER: 10,
	10: "APP_ERROR_HANDLER",
	APP_WARN_HANDLER: 11,
	11: "APP_WARN_HANDLER",
	FUNCTION_REF: 12,
	12: "FUNCTION_REF",
	ASYNC_COMPONENT_LOADER: 13,
	13: "ASYNC_COMPONENT_LOADER",
	SCHEDULER: 14,
	14: "SCHEDULER",
	COMPONENT_UPDATE: 15,
	15: "COMPONENT_UPDATE",
	APP_UNMOUNT_CLEANUP: 16,
	16: "APP_UNMOUNT_CLEANUP"
}, zn = {
	sp: "serverPrefetch hook",
	bc: "beforeCreate hook",
	c: "created hook",
	bm: "beforeMount hook",
	m: "mounted hook",
	bu: "beforeUpdate hook",
	u: "updated",
	bum: "beforeUnmount hook",
	um: "unmounted hook",
	a: "activated hook",
	da: "deactivated hook",
	ec: "errorCaptured hook",
	rtc: "renderTracked hook",
	rtg: "renderTriggered hook",
	0: "setup function",
	1: "render function",
	2: "watcher getter",
	3: "watcher callback",
	4: "watcher cleanup function",
	5: "native event handler",
	6: "component event handler",
	7: "vnode hook",
	8: "directive hook",
	9: "transition hook",
	10: "app errorHandler",
	11: "app warnHandler",
	12: "ref function",
	13: "async component loader",
	14: "scheduler flush",
	15: "component update",
	16: "app unmount cleanup function"
};
function Bn(e, t, n, r) {
	try {
		return r ? e(...r) : e();
	} catch (e) {
		Hn(e, t, n);
	}
}
function Vn(e, t, n, r) {
	if (v(e)) {
		let i = Bn(e, t, n, r);
		return i && S(i) && i.catch((e) => {
			Hn(e, t, n);
		}), i;
	}
	if (p(e)) {
		let i = [];
		for (let a = 0; a < e.length; a++) i.push(Vn(e[a], t, n, r));
		return i;
	}
}
function Hn(e, t, n, i = !0) {
	let a = t ? t.vnode : null, { errorHandler: o, throwUnhandledErrorInProduction: s } = t && t.appContext.config || r;
	if (t) {
		let r = t.parent, i = t.proxy, a = `https://vuejs.org/error-reference/#runtime-${n}`;
		for (; r;) {
			let t = r.ec;
			if (t) {
				for (let n = 0; n < t.length; n++) if (t[n](e, i, a) === !1) return;
			}
			r = r.parent;
		}
		if (o) {
			tt(), Bn(o, null, 10, [
				e,
				i,
				a
			]), nt();
			return;
		}
	}
	Un(e, n, a, i, s);
}
function Un(e, t, n, r = !0, i = !1) {
	if (i) throw e;
	console.error(e);
}
var Wn = [], Gn = -1, Kn = [], qn = null, Jn = 0, Yn = /* @__PURE__ */ Promise.resolve(), Xn = null;
function Zn(e) {
	let t = Xn || Yn;
	return e ? t.then(this ? e.bind(this) : e) : t;
}
function Qn(e) {
	let t = Gn + 1, n = Wn.length;
	for (; t < n;) {
		let r = t + n >>> 1, i = Wn[r], a = or(i);
		a < e || a === e && i.flags & 2 ? t = r + 1 : n = r;
	}
	return t;
}
function $n(e) {
	if (!(e.flags & 1)) {
		let t = or(e), n = Wn[Wn.length - 1];
		!n || !(e.flags & 2) && t >= or(n) ? Wn.push(e) : Wn.splice(Qn(t), 0, e), e.flags |= 1, er();
	}
}
function er() {
	Xn ||= Yn.then(sr);
}
function tr(e) {
	if (!p(e)) qn && e.id === -1 ? qn.splice(Jn + 1, 0, e) : e.flags & 1 || (Kn.push(e), e.flags |= 1);
	else for (let t = 0; t < e.length; t++) Kn.push(e[t]);
	er();
}
function nr(e, t, n, r = Gn + 1) {
	for (; r < Wn.length; r++) {
		let n = Wn[r];
		if (n && n.flags & 2) {
			if (e && n.id !== e.uid || t !== void 0 && !(n.id >= t)) continue;
			Wn.splice(r, 1), r = e ? r - 1 : Gn, n.flags & 4 && (n.flags &= -2), n(), n.flags & 4 || (n.flags &= -2);
		}
	}
}
function rr(e, t, n = 0) {
	if (Kn.length) {
		let e = Kn, r = 0;
		if (t) {
			e = [];
			for (let i = 0; i < Kn.length; i++) {
				let a = Kn[i];
				(a.i === void 0 ? t.has(a) : !a.i || a.i.uid < n) ? Kn[r++] = a : e.push(a);
			}
		}
		let i = [...new Set(e)].sort((e, t) => or(e) - or(t));
		if (Kn.length = r, qn) {
			for (let e = 0; e < i.length; e++) qn.push(i[e]);
			return;
		}
		for (qn = i, Jn = 0; Jn < qn.length; Jn++) {
			let e = qn[Jn];
			e.flags & 4 && (e.flags &= -2), e.flags & 8 || e(), e.flags &= -2;
		}
		qn = null, Jn = 0;
	}
}
var ir = !1;
function ar(e, t) {
	if (ir) {
		e();
		return;
	}
	let n = t === void 0 ? void 0 : new Set(Kn);
	e(), ir = !0;
	try {
		nr(void 0, t), rr(void 0, n, t);
	} finally {
		ir = !1;
	}
}
var or = (e) => e.id == null ? e.flags & 2 ? -1 : Infinity : e.id;
function sr(e) {
	try {
		for (Gn = 0; Gn < Wn.length; Gn++) {
			let e = Wn[Gn];
			e && !(e.flags & 8) && (e.flags & 4 && (e.flags &= -2), Bn(e, e.i, e.i ? 15 : 14), e.flags & 4 || (e.flags &= -2));
		}
	} finally {
		for (; Gn < Wn.length; Gn++) {
			let e = Wn[Gn];
			e && (e.flags &= -2);
		}
		Gn = -1, Wn.length = 0, rr(e), Xn = null, (Wn.length || Kn.length) && sr(e);
	}
}
var cr, lr = [];
function ur(e, t) {
	cr = e, cr ? (cr.enabled = !0, lr.forEach(({ event: e, args: t }) => cr.emit(e, ...t)), lr = []) : typeof window < "u" && window.HTMLElement && !(window.navigator?.userAgent)?.includes("jsdom") ? ((t.__VUE_DEVTOOLS_HOOK_REPLAY__ = t.__VUE_DEVTOOLS_HOOK_REPLAY__ || []).push((e) => {
		ur(e, t);
	}), setTimeout(() => {
		cr || (t.__VUE_DEVTOOLS_HOOK_REPLAY__ = null, lr = []);
	}, 3e3)) : lr = [];
}
var dr = null, fr = null;
function pr(e) {
	let t = dr;
	return dr = e, fr = e && e.type.__scopeId || null, t;
}
function mr(e) {
	fr = e;
}
function hr() {
	fr = null;
}
var gr = (e) => R;
function R(e, t = dr, n) {
	if (!t || e._n) return e;
	let r = (...n) => {
		r._d && hs(-1);
		let i = pr(t), a = ds.length, o;
		try {
			o = e(...n);
		} finally {
			for (let e = ds.length; e > a; e--) ps();
			pr(i), r._d && hs(1);
		}
		return o;
	};
	return r._n = !0, r._c = !0, r._d = !0, r;
}
function _r(e, t) {
	if (dr === null) return e;
	let n = Qs(dr), i = e.dirs ||= [];
	for (let e = 0; e < t.length; e++) {
		let [a, o, s, c = r] = t[e];
		a && (v(a) && (a = {
			mounted: a,
			updated: a
		}), a.deep && Nn(o), i.push({
			dir: a,
			instance: n,
			value: o,
			oldValue: void 0,
			arg: s,
			modifiers: c
		}));
	}
	return e;
}
function vr(e, t, n, r) {
	let i = e.dirs, a = t && t.dirs;
	for (let o = 0; o < i.length; o++) {
		let s = i[o];
		a && (s.oldValue = a[o].value);
		let c = s.dir[r];
		c && (tt(), Vn(c, n, 8, [
			e.el,
			s,
			e,
			t
		]), nt());
	}
}
function yr(e, t) {
	if (Ps) {
		let n = Ps.provides, r = Ps.parent && Ps.parent.provides;
		r === n && (n = Ps.provides = Object.create(r)), n[e] = t;
	}
}
function br(e, t, n = !1) {
	let r = Fs();
	if (r || ro) {
		let i = ro ? ro._context.provides : r ? r.parent == null || r.ce ? r.vnode.appContext && r.vnode.appContext.provides : r.parent.provides : void 0;
		if (i && e in i) return i[e];
		if (arguments.length > 1) return n && v(t) ? t.call(r && r.proxy) : t;
	}
}
function xr() {
	return !!(Fs() || ro);
}
var Sr = /* @__PURE__ */ Symbol.for("v-scx"), Cr = () => br(Sr);
function wr(e, t) {
	return Dr(e, null, t);
}
function Tr(e, t) {
	return Dr(e, null, { flush: "post" });
}
function Er(e, t) {
	return Dr(e, null, { flush: "sync" });
}
function z(e, t, n) {
	return Dr(e, t, n);
}
function Dr(e, t, n = r) {
	let { immediate: i, deep: o, flush: s, once: c } = n, u = l({}, n), d = t && i || !t && s !== "post", f;
	if (Vs) {
		if (s === "sync") {
			let e = Cr();
			f = e.__watcherHandles ||= [];
		} else if (!d) {
			let e = () => {};
			return e.stop = a, e.resume = a, e.pause = a, e;
		}
	}
	let p = Ps;
	u.call = (e, t, n) => Vn(e, p, t, n);
	let m = !1;
	s === "post" ? u.scheduler = (e) => {
		e.i = p, Lo(e, p && p.suspense);
	} : s !== "sync" && (m = !0, u.scheduler = (e, t) => {
		t ? e() : $n(e);
	}), u.augmentJob = (e) => {
		t && (e.flags |= 4), m && (e.flags |= 2, p && (e.id = p.uid, e.i = p));
	};
	let h = Mn(e, t, u);
	return Vs && (f ? f.push(h) : d && h()), h;
}
function Or(e, t, n) {
	let r = this.proxy, i = y(e) ? e.includes(".") ? kr(r, e) : () => r[e] : e.bind(r, r), a;
	v(t) ? a = t : (a = t.handler, n = t);
	let o = Rs(this), s = Dr(i, a.bind(r), n);
	return o(), s;
}
function kr(e, t) {
	let n = t.split(".");
	return () => {
		let t = e;
		for (let e = 0; e < n.length && t; e++) t = t[n[e]];
		return t;
	};
}
var Ar = /* @__PURE__ */ new WeakMap(), jr = /* @__PURE__ */ Symbol("_vte"), Mr = (e) => e.__isTeleport, Nr = (e) => e && (e.disabled || e.disabled === ""), Pr = (e) => e && (e.defer || e.defer === ""), Fr = (e) => typeof SVGElement < "u" && e instanceof SVGElement, Ir = (e) => typeof MathMLElement == "function" && e instanceof MathMLElement, Lr = (e, t) => {
	let n = e && e.to;
	return y(n) ? t ? t(n) : null : n;
}, Rr = {
	name: "Teleport",
	__isTeleport: !0,
	process(e, t, n, r, i, a, o, s, c, l) {
		let { mc: u, pc: d, pbc: f, o: { insert: p, querySelector: m, createText: h, createComment: g, parentNode: _ } } = l, v = Nr(t.props), { dynamicChildren: y } = t, b = (e, t, n) => {
			e.shapeFlag & 16 && u(e.children, t, n, i, a, o, s, c);
		}, x = (e = t) => {
			let n = Nr(e.props), r = e.target = Lr(e.props, m), a = Ur(r, e, h, p);
			r && (o !== "svg" && Fr(r) ? o = "svg" : o !== "mathml" && Ir(r) && (o = "mathml"), i && i.isCE && (i.ce._teleportTargets || (i.ce._teleportTargets = /* @__PURE__ */ new Set())).add(r), n || (b(e, r, a), Hr(e, !1)));
		}, S = (e) => {
			let t = () => {
				if (Ar.get(e) === t) {
					if (Ar.delete(e), Nr(e.props)) {
						let t = _(e.el) || n;
						b(e, t, e.anchor), Hr(e, !0);
					}
					x(e);
				}
			};
			Ar.set(e, t), Lo(t, a);
		};
		if (e == null) {
			let e = t.el = h(""), i = t.anchor = h("");
			if (p(e, n, r), p(i, n, r), Pr(t.props) || a && a.pendingBranch) {
				S(t);
				return;
			}
			v && (b(t, n, i), Hr(t, !0)), x();
		} else {
			t.el = e.el;
			let r = t.anchor = e.anchor, u = Ar.get(e);
			if (u) {
				u.flags |= 8, Ar.delete(e), S(t);
				return;
			}
			t.targetStart = e.targetStart;
			let p = t.target = e.target, h = t.targetAnchor = e.targetAnchor, g = Nr(e.props), _ = g ? n : p, b = g ? r : h;
			if (o === "svg" || Fr(p) ? o = "svg" : (o === "mathml" || Ir(p)) && (o = "mathml"), y ? (f(e.dynamicChildren, y, _, i, a, o, s), Wo(e, t, !0)) : c || d(e, t, _, b, i, a, o, s, !1), v) g ? t.props && e.props && t.props.to !== e.props.to && (t.props.to = e.props.to) : zr(t, n, r, l, 1);
			else if ((t.props && t.props.to) !== (e.props && e.props.to)) {
				let e = Lr(t.props, m);
				e && (t.target = e, zr(t, e, null, l, 0));
			} else g && zr(t, p, h, l, 1);
			Hr(t, v);
		}
	},
	remove(e, t, n, { um: r, o: { remove: i } }, a) {
		let { shapeFlag: o, children: s, anchor: c, targetStart: l, targetAnchor: u, target: d, props: f } = e, p = Nr(f), m = a || !p, h = Ar.get(e);
		if (h && (h.flags |= 8, Ar.delete(e)), d && (i(l), i(u)), a && i(c), !h && (p || d) && o & 16) for (let e = 0; e < s.length; e++) {
			let i = s[e];
			r(i, t, n, m, !!i.dynamicChildren);
		}
	},
	move: zr,
	hydrate: Br
};
function zr(e, t, n, { o: { insert: r }, m: i }, a = 2) {
	a === 0 && (e.targetStart && r(e.targetStart, t, n), r(e.targetAnchor, t, n), n = e.targetAnchor);
	let { el: o, anchor: s, shapeFlag: c, children: l, props: u } = e, d = a === 2;
	if (d && r(o, t, n), !Ar.has(e) && (!d || Nr(u)) && c & 16) for (let e = 0; e < l.length; e++) i(l[e], t, n, 2);
	d && r(s, t, n);
}
function Br(e, t, n, r, i, a, { o: { nextSibling: o, parentNode: s, querySelector: c, insert: l, createText: u } }, d) {
	function f(e, n) {
		let r = n;
		for (; r;) {
			if (r && r.nodeType === 8) {
				if (r.data === "teleport start anchor") t.targetStart = r;
				else if (r.data === "teleport anchor") {
					t.targetAnchor = r, e._lpa = t.targetAnchor && o(t.targetAnchor);
					break;
				}
			}
			r = o(r);
		}
	}
	function p(e, t) {
		t.anchor = d(o(e), t, s(e), n, r, i, a);
	}
	let m = t.target = Lr(t.props, c), h = Nr(t.props);
	if (m) {
		let c = m._lpa || m.firstChild;
		t.shapeFlag & 16 && (h ? (p(e, t), f(m, c), t.targetAnchor || Ur(m, t, u, l, s(e) === m ? e : null)) : (t.anchor = o(e), f(m, c), t.targetAnchor || Ur(m, t, u, l), d(c && o(c), t, m, n, r, i, a))), Hr(t, h);
	} else h && t.shapeFlag & 16 && (p(e, t), t.targetStart = e, t.targetAnchor = o(e));
	return t.anchor && o(t.anchor);
}
var Vr = Rr;
function Hr(e, t) {
	let n = e.ctx;
	if (n && n.ut) {
		let r, i;
		for (t ? (r = e.el, i = e.anchor) : (r = e.targetStart, i = e.targetAnchor); r && r !== i;) r.nodeType === 1 && r.setAttribute("data-v-owner", n.uid), r = r.nextSibling;
		n.ut();
	}
}
function Ur(e, t, n, r, i = null) {
	let a = t.targetStart = n(""), o = t.targetAnchor = n("");
	return a[jr] = o, e && (r(a, e, i), r(o, e, i)), o;
}
var Wr = /* @__PURE__ */ Symbol("_leaveCb"), Gr = /* @__PURE__ */ Symbol("_enterCb");
function Kr() {
	let e = {
		isMounted: !1,
		isLeaving: !1,
		isUnmounting: !1,
		leavingVNodes: /* @__PURE__ */ new Map()
	};
	return Qi(() => {
		e.isMounted = !0;
	}), ta(() => {
		e.isUnmounting = !0;
	}), e;
}
var qr = [Function, Array], Jr = {
	mode: String,
	appear: Boolean,
	persisted: Boolean,
	onBeforeEnter: qr,
	onEnter: qr,
	onAfterEnter: qr,
	onEnterCancelled: qr,
	onBeforeLeave: qr,
	onLeave: qr,
	onAfterLeave: qr,
	onLeaveCancelled: qr,
	onBeforeAppear: qr,
	onAppear: qr,
	onAfterAppear: qr,
	onAppearCancelled: qr
}, Yr = {
	name: "BaseTransition",
	props: Jr,
	setup(e, { slots: t }) {
		let n = Fs(), r = Kr();
		return () => {
			let i = t.default && ri(t.default(), !0), a = i && i.length ? Xr(i) : n.subTree ? J() : void 0;
			if (!a) return;
			let o = /* @__PURE__ */ sn(e), { mode: s } = o;
			if (r.isLeaving) return ei(a);
			let c = ti(a);
			if (!c) return ei(a);
			let l = $r(c, o, r, n, (e) => l = e);
			c.type !== ls && ni(c, l);
			let u = n.subTree && ti(n.subTree);
			if (u && u.type !== ls && !vs(u, c) && ii(n.subTree)) {
				let e = $r(u, o, r, n);
				if (ni(u, e), s === "out-in" && c.type !== ls) return r.isLeaving = !0, e.afterLeave = () => {
					r.isLeaving = !1, n.job.flags & 8 || n.update(), delete e.afterLeave, u = void 0;
				}, ei(a);
				s === "in-out" && c.type !== ls ? e.delayLeave = (e, t, n) => {
					let i = Qr(r, u);
					i[String(u.key)] = u, e[Wr] = () => {
						t(), e[Wr] = void 0, delete l.delayedLeave, u = void 0;
					}, l.delayedLeave = () => {
						n(), delete l.delayedLeave, u = void 0;
					};
				} : u = void 0;
			} else u &&= void 0;
			return a;
		};
	}
};
function Xr(e) {
	let t = e[0];
	if (e.length > 1) {
		for (let n of e) if (n.type !== ls) {
			t = n;
			break;
		}
	}
	return t;
}
var Zr = Yr;
function Qr(e, t) {
	let { leavingVNodes: n } = e, r = n.get(t.type);
	return r || (r = /* @__PURE__ */ Object.create(null), n.set(t.type, r)), r;
}
function $r(e, t, n, r, i) {
	let { appear: a, mode: o, persisted: s = !1, onBeforeEnter: c, onEnter: l, onAfterEnter: u, onEnterCancelled: d, onBeforeLeave: f, onLeave: m, onAfterLeave: h, onLeaveCancelled: g, onBeforeAppear: _, onAppear: v, onAfterAppear: y, onAppearCancelled: b } = t, x = String(e.key), S = Qr(n, e), C = (e, t) => {
		e && Vn(e, r, 9, t);
	}, w = (e, t) => {
		let n = t[1];
		C(e, t), p(e) ? e.every((e) => e.length <= 1) && n() : e.length <= 1 && n();
	}, T = {
		mode: o,
		persisted: s,
		beforeEnter(t) {
			let r = c;
			if (!n.isMounted) {
				if (a) r = _ || c;
				else return;
			}
			t[Wr] && t[Wr](!0);
			let i = S[x];
			if (i && vs(e, i)) {
				let e = i.el[Wr];
				if (!e) {
					let t = ii(i);
					e = t && t.el[Wr];
				}
				e && e();
			}
			C(r, [t]);
		},
		enter(t) {
			if (S[x] === e) return;
			let r = l, i = u, o = d;
			if (!n.isMounted) {
				if (a) r = v || l, i = y || u, o = b || d;
				else return;
			}
			let s = !1;
			t[Gr] = (e) => {
				s || (s = !0, C(e ? o : i, [t]), T.delayedLeave && T.delayedLeave(), t[Gr] = void 0);
			};
			let c = t[Gr].bind(null, !1);
			r ? w(r, [t, c]) : c();
		},
		leave(t, r) {
			let i = String(e.key);
			if (t[Gr] && t[Gr](!0), n.isUnmounting) return r();
			C(f, [t]);
			let a = !1;
			t[Wr] = (n) => {
				a || (a = !0, r(), C(n ? g : h, [t]), t[Wr] = void 0, S[i] === e && delete S[i]);
			};
			let o = t[Wr].bind(null, !1);
			S[i] = e, m ? w(m, [t, o]) : o();
		},
		clone(e) {
			let a = $r(e, t, n, r, i);
			return i && i(a), a;
		}
	};
	return T;
}
function ei(e) {
	if (Bi(e)) return e = ws(e), e.children = null, e;
}
function ti(e) {
	if (!Bi(e)) return Mr(e.type) && e.children ? Xr(e.children) : e;
	if (e.component) return e.component.subTree;
	let { shapeFlag: t, children: n } = e;
	if (n) {
		if (t & 16) return n[0];
		if (t & 32 && v(n.default)) return n.default();
	}
}
function ni(e, t) {
	if (e.shapeFlag & 6 && e.component) {
		e.transition = t;
		let n = e.component.subTree;
		ni(Mr(n.type) && ti(n) || n, t);
	} else if (e.shapeFlag & 128) e.ssContent.transition = t.clone(e.ssContent), e.ssFallback.transition = t.clone(e.ssFallback);
	else if (e.transition = t, e.type === V && p(e.children)) {
		let n = fo(e.children, !1);
		n && ni(n, t);
	}
}
function ri(e, t = !1, n) {
	let r = [], i = 0;
	for (let a = 0; a < e.length; a++) {
		let o = e[a], s = n == null ? o.key : String(n) + String(o.key == null ? a : o.key);
		o.type === V ? (o.patchFlag & 128 && i++, r = r.concat(ri(o.children, t, s))) : (t || o.type !== ls) && r.push(s == null ? o : ws(o, { key: s }));
	}
	if (i > 1) for (let e = 0; e < r.length; e++) r[e].patchFlag = -2;
	return r;
}
function ii(e) {
	if (e.component) return ii(e.component.subTree);
	if (e.type === V) {
		let t = p(e.children) && fo(e.children, !1);
		return t ? ii(t) : void 0;
	}
	if (e.type !== ls) return e;
}
// @__NO_SIDE_EFFECTS__
function ai(e, t) {
	return v(e) ? /* @__PURE__ */ l({ name: e.name }, t, { setup: e }) : e;
}
function oi() {
	let e = Fs();
	return e ? (e.appContext.config.idPrefix || "v") + "-" + e.ids[0] + e.ids[1]++ : "";
}
function si(e) {
	e.ids = [
		e.ids[0] + e.ids[2]++ + "-",
		0,
		0
	];
}
function ci(e) {
	let t = Fs(), n = /* @__PURE__ */ P(null);
	if (t) {
		let i = t.refs === r ? t.refs = {} : t.refs;
		Object.defineProperty(i, e, {
			enumerable: !0,
			get: () => n.value,
			set: (e) => n.value = e
		});
	}
	return n;
}
function li(e, t) {
	let n;
	return !!((n = Object.getOwnPropertyDescriptor(e, t)) && !n.configurable);
}
var ui = /* @__PURE__ */ new WeakMap();
function di(e, t, n, i, a = !1) {
	if (p(e)) {
		e.forEach((e, r) => di(e, t && (p(t) ? t[r] : t), n, i, a));
		return;
	}
	if (Li(i) && !a) {
		i.shapeFlag & 512 && i.type.__asyncResolved && i.component.subTree.component && di(e, t, n, i.component.subTree);
		return;
	}
	let s = i.shapeFlag & 4 ? Qs(i.component) : i.el, c = a ? null : s, { i: l, r: d } = e, m = t && t.r, h = l.refs === r ? l.refs = {} : l.refs, g = l.setupState, _ = /* @__PURE__ */ sn(g), b = g === r ? o : (e) => !li(h, e) && f(_, e), x = (e, t) => !(t && li(h, t));
	if (m != null && m !== d) {
		if (fi(t), y(m)) h[m] = null, b(m) && (g[m] = null);
		else if (/* @__PURE__ */ dn(m)) {
			let e = t;
			x(m, e.k) && (m.value = null), e.k && (h[e.k] = null);
		}
	}
	if (v(d)) Bn(d, l, 12, [c, h]);
	else {
		let t = y(d), r = /* @__PURE__ */ dn(d);
		if (t || r) {
			let i = () => {
				if (e.f) {
					let n = t ? b(d) ? g[d] : h[d] : x(d) || !e.k ? d.value : h[e.k];
					if (a) p(n) && u(n, s);
					else if (p(n)) n.includes(s) || n.push(s);
					else if (t) h[d] = [s], b(d) && (g[d] = h[d]);
					else {
						let t = [s];
						x(d, e.k) && (d.value = t), e.k && (h[e.k] = t);
					}
				} else t ? (h[d] = c, b(d) && (g[d] = c)) : r && (x(d, e.k) && (d.value = c), e.k && (h[e.k] = c));
			};
			if (c) {
				let t = () => {
					i(), ui.delete(e);
				};
				t.id = -1, ui.set(e, t), Lo(t, n);
			} else fi(e), i();
		}
	}
}
function fi(e) {
	let t = ui.get(e);
	t && (t.flags |= 8, ui.delete(e));
}
var pi = !1, mi = () => {
	pi ||= (console.error("Hydration completed but contains mismatches."), !0);
}, hi = (e) => e.namespaceURI.includes("svg") && e.tagName !== "foreignObject", gi = (e) => e.namespaceURI.includes("MathML"), _i = (e) => {
	if (e.nodeType === 1) {
		if (hi(e)) return "svg";
		if (gi(e)) return "mathml";
	}
}, vi = (e) => e.nodeType === 8;
function yi(e) {
	let { mt: t, p: n, o: { patchProp: r, createText: i, nextSibling: a, parentNode: o, remove: c, insert: l, createComment: u } } = e, d = (e, t) => {
		t.hasChildNodes() ? (f(t.firstChild, e, null, null, null), rr(), t._vnode = e) : (n(null, e, t), rr(), t._vnode = e);
	}, f = (n, r, s, c, u, d = !1) => {
		d ||= !!r.dynamicChildren;
		let b = vi(n) && n.data === "[", x = () => g(n, r, s, c, u, b), { type: S, ref: C, shapeFlag: w, patchFlag: T } = r, E = n.nodeType;
		r.el = n, T === -2 && (d = !1, r.dynamicChildren = null);
		let D = null;
		switch (S) {
			case cs:
				E === 3 ? (n.data !== r.children && (mi(), n.data = r.children), D = a(n)) : r.children === "" ? (l(r.el = i(""), o(n), n), D = n) : D = x();
				break;
			case ls:
				y(n) ? (D = a(n), v(r.el = n.content.firstChild, n, s)) : D = E !== 8 || b ? x() : a(n);
				break;
			case us:
				if (b && (n = a(n), E = n.nodeType), E === 1 || E === 3) {
					D = n;
					let e = !r.children.length;
					for (let t = 0; t < r.staticCount; t++) e && (r.children += D.nodeType === 1 ? D.outerHTML : D.data), t === r.staticCount - 1 && (r.anchor = D), D = a(D);
					return b ? a(D) : D;
				}
				x();
				break;
			case V:
				D = b ? h(n, r, s, c, u, d) : x();
				break;
			default: if (w & 1) D = (E !== 1 || r.type.toLowerCase() !== n.tagName.toLowerCase()) && !y(n) ? x() : p(n, r, s, c, u, d);
			else if (w & 6) {
				r.slotScopeIds = u;
				let e = o(n);
				if (D = b ? _(n) : vi(n) && n.data === "teleport start" ? _(n, n.data, "teleport end") : a(n), t(r, e, null, s, c, _i(e), d), (Li(r) || r.component.asyncDep) && !r.component.subTree) {
					let t;
					b ? (t = K(us), t.anchor = D ? D.previousSibling : e.lastChild) : t = n.nodeType === 3 ? q("") : K(n.nodeType === 8 ? ls : "div"), t.el = n, r.component.subTree = t;
				}
			} else w & 64 ? D = E === 8 ? r.type.hydrate(n, r, s, c, u, d, e, m) : x() : w & 128 && (D = r.type.hydrate(n, r, s, c, _i(o(n)), u, d, e, f));
		}
		return C != null && di(C, null, c, r), D;
	}, p = (e, t, n, i, a, o) => {
		o ||= !!t.dynamicChildren;
		let { type: l, dynamicProps: u, props: d, patchFlag: f, shapeFlag: p, dirs: h, transition: g } = t, _ = l === "input" || l === "option", b = !!u;
		if (_ || b || f !== -1) {
			h && vr(t, null, n, "created");
			let l = !1;
			if (y(e)) {
				l = Uo(null, g) && n && n.vnode.props && n.vnode.props.appear;
				let r = e.content.firstChild;
				if (l) {
					let e = r.getAttribute("class");
					e && (r.$cls = e), g.beforeEnter(r);
				}
				v(r, e, n), t.el = e = r;
			}
			if (p & 16 && !(d && (d.innerHTML || d.textContent))) {
				let r = m(e.firstChild, t, e, n, i, a, o);
				for (r && !wi(e, 1) && mi(); r;) {
					let e = r;
					r = r.nextSibling, c(e);
				}
			} else if (p & 8) {
				let n = t.children;
				n[0] === "\n" && (e.tagName === "PRE" || e.tagName === "TEXTAREA") && (n = n.slice(1));
				let { textContent: r } = e;
				r !== n && r !== n.replace(/\r\n|\r/g, "\n") && (wi(e, 0) || mi(), e.textContent = t.children);
			}
			if (d) {
				if (_ || b || !o || f & 48) {
					let t = e.tagName.includes("-"), i = e.namespaceURI.includes("svg") ? "svg" : e.namespaceURI.includes("MathML") ? "mathml" : void 0;
					for (let a in d) if (_ && (a.endsWith("value") || a === "indeterminate") || s(a) && !ee(a) || a[0] === "." || t && !ee(a) || u && u.includes(a)) {
						if (xi(e, a, d[a])) continue;
						r(e, a, null, d[a], i, n);
					}
				} else if (d.onClick) r(e, "onClick", null, d.onClick, void 0, n);
				else if (f & 4 && /* @__PURE__ */ nn(d.style)) for (let e in d.style) d.style[e];
			}
			let x;
			(x = d && d.onVnodeBeforeMount) && ks(x, n, t), h && vr(t, null, n, "beforeMount"), ((x = d && d.onVnodeMounted) || h || l) && as(() => {
				x && ks(x, n, t), l && g.enter(e), h && vr(t, null, n, "mounted");
			}, i);
		}
		return e.nextSibling;
	}, m = (e, t, r, o, s, c, u) => {
		u ||= !!t.dynamicChildren;
		let d = t.children, p = d.length, m = !1;
		for (let t = 0; t < p; t++) {
			let h = u ? d[t] : d[t] = Es(d[t]), g = h.type === cs;
			e ? (g && !u && t + 1 < p && Es(d[t + 1]).type === cs && (l(i(e.data.slice(h.children.length)), r, a(e)), e.data = h.children), e = f(e, h, o, s, c, u)) : g && !h.children ? l(h.el = i(""), r) : (m || (m = !0, wi(r, 1) || mi()), n(null, h, r, null, o, s, _i(r), c));
		}
		return e;
	}, h = (e, t, n, r, i, s) => {
		let { slotScopeIds: c } = t;
		c && (i = i ? i.concat(c) : c);
		let d = o(e), f = m(a(e), t, d, n, r, i, s);
		return f && vi(f) && f.data === "]" ? a(t.anchor = f) : (mi(), l(t.anchor = u("]"), d, f), f);
	}, g = (e, t, r, i, s, l) => {
		if (Ei(e, t) || mi(), t.el = null, l) {
			let t = _(e);
			for (;;) {
				let n = a(e);
				if (n && n !== t) c(n);
				else break;
			}
		}
		let u = a(e), d = o(e);
		return c(e), n(null, t, d, u, r, i, _i(d), s), r && (r.vnode.el = t.el, vo(r, t.el)), u;
	}, _ = (e, t = "[", n = "]") => {
		let r = 0;
		for (; e;) if (e = a(e), e && vi(e) && (e.data === t && r++, e.data === n)) {
			if (r === 0) return a(e);
			r--;
		}
		return e;
	}, v = (e, t, n) => {
		let r = t.parentNode;
		r && r.replaceChild(e, t);
		let i = n;
		for (; i;) i.vnode.el === t && (i.vnode.el = i.subTree.el = e), i = i.parent;
	}, y = (e) => e.nodeType === 1 && e.tagName === "TEMPLATE";
	return [d, f];
}
var bi = /* @__PURE__ */ new Set([
	"src",
	"srcset",
	"href",
	"poster"
]);
function xi(e, t, n) {
	return bi.has(t) ? e.getAttribute(t) === (n == null ? null : `${n}`) : !1;
}
var Si = "data-allow-mismatch", Ci = {
	0: "text",
	1: "children",
	2: "class",
	3: "style",
	4: "attribute"
};
function wi(e, t) {
	if (t === 0 || t === 1) for (; e && !e.hasAttribute(Si);) e = e.parentElement;
	return Ti(e && e.getAttribute(Si), t);
}
function Ti(e, t) {
	if (e == null) return !1;
	if (e === "") return !0;
	{
		let n = e.split(",");
		return t === 0 && n.includes("children") ? !0 : n.includes(Ci[t]);
	}
}
function Ei(e, t) {
	return wi(e.parentElement, 1) || Di(e) || Oi(t);
}
function Di(e) {
	return e.nodeType === 1 && Ti(e.getAttribute(Si), 1);
}
function Oi({ props: e }) {
	let t = e && e[Si];
	return typeof t == "string" && Ti(t, 1);
}
var ki = fe().requestIdleCallback || ((e) => setTimeout(e, 1)), Ai = fe().cancelIdleCallback || ((e) => clearTimeout(e)), ji = (e = 1e4) => (t) => {
	let n = ki(t, { timeout: e });
	return () => Ai(n);
};
function Mi(e) {
	let { top: t, left: n, bottom: r, right: i } = e.getBoundingClientRect(), { innerHeight: a, innerWidth: o } = window;
	return (t > 0 && t < a || r > 0 && r < a) && (n > 0 && n < o || i > 0 && i < o);
}
var Ni = (e) => (t, n) => {
	let r = new IntersectionObserver((e) => {
		for (let n of e) if (n.isIntersecting) {
			r.disconnect(), t();
			break;
		}
	}, e), i = (e) => {
		if (Mi(e)) return t(), r.disconnect(), !1;
		if (getComputedStyle(e).display === "contents") {
			for (let t = 0; t < e.children.length; t++) if (i(e.children[t]) === !1) return !1;
		}
		r.observe(e);
	};
	return n((e) => {
		if (e instanceof Element) return i(e);
	}), () => r.disconnect();
}, Pi = (e) => (t) => {
	if (e) {
		let n = matchMedia(e);
		if (n.matches) t();
		else return n.addEventListener("change", t, { once: !0 }), () => n.removeEventListener("change", t);
	}
}, Fi = (e = []) => (t, n) => {
	y(e) && (e = [e]);
	let r = !1, i = (e) => {
		r || (r = !0, a(), t(), e.target.dispatchEvent(new e.constructor(e.type, e)));
	}, a = () => {
		n((t) => {
			for (let n of e) t.removeEventListener(n, i);
		});
	};
	return n((t) => {
		for (let n of e) t.addEventListener(n, i, { once: !0 });
	}), a;
};
function Ii(e, t) {
	if (vi(e) && e.data === "[") {
		let n = 1, r = e.nextSibling;
		for (; r;) {
			if (r.nodeType === 1) {
				if (t(r) === !1) break;
			} else if (vi(r)) {
				if (r.data === "]") {
					if (--n === 0) break;
				} else r.data === "[" && n++;
			}
			r = r.nextSibling;
		}
	} else t(e);
}
var Li = (e) => !!e.type.__asyncLoader;
// @__NO_SIDE_EFFECTS__
function Ri(e) {
	v(e) && (e = { loader: e });
	let { loader: t, loadingComponent: n, errorComponent: r, delay: i = 200, hydrate: a, timeout: o, suspensible: s = !0, onError: c } = e, l = null, u, d = 0, f = () => (d++, l = null, p()), p = () => {
		let e;
		return l || (e = l = t().catch((e) => {
			if (e = e instanceof Error ? e : Error(String(e)), c) return new Promise((t, n) => {
				c(e, () => t(f()), () => n(e), d + 1);
			});
			throw e;
		}).then((t) => e !== l && l ? l : (t && (t.__esModule || t[Symbol.toStringTag] === "Module") && (t = t.default), u = t, t)));
	};
	return /* @__PURE__ */ ai({
		name: "AsyncComponentWrapper",
		__asyncLoader: p,
		__asyncHydrate(e, t, n) {
			let r = e.isConnected, i = !1;
			(t.bu ||= []).push(() => i = !0);
			let o = () => {
				i || !e.parentNode || r && !e.isConnected || n();
			}, s = a ? () => {
				let n = a(o, (t) => Ii(e, t));
				n && (t.bum ||= []).push(n);
			} : o;
			u ? s() : p().then(() => !t.isUnmounted && s());
		},
		get __asyncResolved() {
			return u;
		},
		setup() {
			let e = Ps;
			if (si(e), u) return () => zi(u, e);
			let t = (t) => {
				l = null, Hn(t, e, 13, !r);
			};
			if (s && e.suspense || Vs) return p().then((t) => () => zi(t, e)).catch((e) => (t(e), () => r ? K(r, { error: e }) : null));
			let a = /* @__PURE__ */ N(!1), c = /* @__PURE__ */ N(), d = /* @__PURE__ */ N(!!i), f, m;
			return na(() => {
				f != null && clearTimeout(f), m != null && clearTimeout(m);
			}), i && (m = setTimeout(() => {
				e.isUnmounted || (d.value = !1);
			}, i)), o != null && (f = setTimeout(() => {
				if (!e.isUnmounted && !a.value && !c.value) {
					let e = /* @__PURE__ */ Error(`Async component timed out after ${o}ms.`);
					t(e), c.value = e;
				}
			}, o)), p().then(() => {
				e.isUnmounted || (a.value = !0, e.parent && Bi(e.parent.vnode) && e.parent.update());
			}).catch((n) => {
				e.isUnmounted ? l = null : (t(n), c.value = n);
			}), () => {
				if (a.value && u) return zi(u, e);
				if (c.value && r) return K(r, { error: c.value });
				if (n && !d.value) return zi(n, e);
			};
		}
	});
}
function zi(e, t) {
	let { ref: n, props: r, children: i, ce: a } = t.vnode, o = K(e, r, i);
	return o.ref = n, o.ce = a, delete t.vnode.ce, o;
}
var Bi = (e) => e.type.__isKeepAlive, Vi = {
	name: "KeepAlive",
	__isKeepAlive: !0,
	props: {
		include: [
			String,
			RegExp,
			Array
		],
		exclude: [
			String,
			RegExp,
			Array
		],
		max: [String, Number]
	},
	setup(e, { slots: t }) {
		let n = Fs(), r = n.ctx;
		if (!r.renderer) return () => {
			let e = t.default && t.default();
			return e && e.length === 1 ? e[0] : e;
		};
		let i = /* @__PURE__ */ new Map(), a = /* @__PURE__ */ new Set(), o = null, s = n.suspense, { renderer: { p: c, m: l, um: u, o: { createElement: d } } } = r, f = d("div");
		r.activate = (e, t, n, r, i) => {
			let a = e.component;
			l(e, t, n, 0, s), c(a.vnode, e, t, n, a, s, r, e.slotScopeIds, i), Lo(() => {
				a.isDeactivated = !1, a.a && se(a.a);
				let t = e.props && e.props.onVnodeMounted;
				t && ks(t, a.parent, e);
			}, s);
		}, r.deactivate = (e) => {
			let t = e.component;
			qo(t.m), qo(t.a), l(e, f, null, 1, s), Lo(() => {
				t.da && se(t.da);
				let n = e.props && e.props.onVnodeUnmounted;
				n && ks(n, t.parent, e), t.isDeactivated = !0;
			}, s);
		};
		function p(e) {
			qi(e), u(e, n, s, !0);
		}
		function m(e) {
			i.forEach((t, n) => {
				let r = $s(Li(t) ? t.type.__asyncResolved || {} : t.type);
				r && !e(r) && h(n);
			});
		}
		function h(e) {
			let t = i.get(e);
			t && (!o || !vs(t, o)) ? p(t) : o && (qi(o), t && qi(t)), i.delete(e), a.delete(e);
		}
		z(() => [e.include, e.exclude], ([e, t]) => {
			e && m((t) => Hi(e, t)), t && m((e) => !Hi(t, e));
		}, {
			flush: "post",
			deep: !0
		});
		let g = null, _ = () => {
			g != null && (Yo(n.subTree.type) ? Lo(() => {
				let e = Ji(n.subTree);
				e.component && i.set(g, e);
			}, n.subTree.suspense) : i.set(g, Ji(n.subTree)));
		};
		return Qi(_), ea(_), ta(() => {
			i.forEach((e) => {
				let { subTree: t, suspense: r } = n, i = Ji(t);
				if (e.type === i.type && e.key === i.key) {
					qi(i);
					let e = i.component.da;
					e && Lo(e, r);
				} else p(e);
			});
		}), () => {
			if (g = null, !t.default) return o = null;
			let n = t.default(), r = n[0];
			if (n.length > 1) return o = null, n;
			if (!_s(r) || !(r.shapeFlag & 4) && !(r.shapeFlag & 128)) return o = null, r;
			let s = Ji(r);
			if (s.type === ls) return o = null, s;
			let c = s.type, l = $s(Li(s) ? s.type.__asyncResolved || {} : c), { include: u, exclude: d, max: f } = e;
			if (u && (!l || !Hi(u, l)) || d && l && Hi(d, l)) return s.shapeFlag &= -257, o = s, r;
			let p = s.key == null ? c : s.key, m = i.get(p);
			return s.el && (s = ws(s), r.shapeFlag & 128 && (r.ssContent = s)), g = p, m ? (s.el = m.el, s.component = m.component, s.transition && ni(s, s.transition), s.shapeFlag |= 512, a.delete(p), a.add(p)) : (a.add(p), f && a.size > parseInt(f, 10) && h(a.values().next().value)), s.shapeFlag |= 256, o = s, Yo(r.type) ? r : s;
		};
	}
};
function Hi(e, t) {
	return p(e) ? e.some((e) => Hi(e, t)) : y(e) ? e.split(",").includes(t) : _(e) ? (e.lastIndex = 0, e.test(t)) : !1;
}
function Ui(e, t) {
	Gi(e, "a", t);
}
function Wi(e, t) {
	Gi(e, "da", t);
}
function Gi(e, t, n = Ps) {
	let r = e.__wdc ||= () => {
		let t = n;
		for (; t;) {
			if (t.isDeactivated) return;
			t = t.parent;
		}
		return e();
	};
	if (Yi(t, r, n), n) {
		let e = n.parent;
		for (; e && e.parent;) Bi(e.parent.vnode) && Ki(r, t, n, e), e = e.parent;
	}
}
function Ki(e, t, n, r) {
	let i = Yi(t, e, r, !0);
	na(() => {
		u(r[t], i);
	}, n);
}
function qi(e) {
	e.shapeFlag &= -257, e.shapeFlag &= -513;
}
function Ji(e) {
	return e.shapeFlag & 128 ? e.ssContent : e;
}
function Yi(e, t, n = Ps, r = !1) {
	if (n) {
		let i = n[e] || (n[e] = []), a = t.__weh ||= (...r) => {
			tt();
			let i = Rs(n), a = Vn(t, n, e, r);
			return i(), nt(), a;
		};
		return r ? i.unshift(a) : i.push(a), a;
	}
}
var Xi = (e) => (t, n = Ps) => {
	Vs && e !== "sp" || Yi(e, (...e) => t(...e), n);
}, Zi = Xi("bm"), Qi = Xi("m"), $i = Xi("bu"), ea = Xi("u"), ta = Xi("bum"), na = Xi("um"), ra = Xi("sp"), ia = Xi("rtg"), aa = Xi("rtc");
function oa(e, t = Ps) {
	Yi("ec", e, t);
}
var sa = "components", ca = "directives";
function B(e, t) {
	return fa(sa, e, !0, t) || e;
}
var la = /* @__PURE__ */ Symbol.for("v-ndc");
function ua(e) {
	return y(e) ? fa(sa, e, !1) || e : e || la;
}
function da(e) {
	return fa(ca, e);
}
function fa(e, t, n = !0, r = !1) {
	let i = dr || Ps;
	if (i) {
		let n = i.type;
		if (e === sa) {
			let e = $s(n, !1);
			if (e && (e === t || e === O(t) || e === ie(O(t)))) return n;
		}
		let a = pa(i[e] || n[e], t) || pa(i.appContext[e], t);
		return !a && r ? n : a;
	}
}
function pa(e, t) {
	return e && (e[t] || e[O(t)] || e[ie(O(t))]);
}
function ma(e, t, n, r) {
	let i, a = n && n[r], o = p(e);
	if (o || y(e)) {
		let n = o && /* @__PURE__ */ nn(e), r = !1, s = !1;
		n && (r = !/* @__PURE__ */ an(e), s = /* @__PURE__ */ rn(e), e = gt(e)), i = Array(e.length);
		for (let n = 0, o = e.length; n < o; n++) i[n] = t(r ? s ? un(ln(e[n])) : ln(e[n]) : e[n], n, void 0, a && a[n]);
	} else if (typeof e == "number") {
		if (!Number.isInteger(e) || e < 0) i = [];
		else {
			i = Array(e);
			for (let n = 0; n < e; n++) i[n] = t(n + 1, n, void 0, a && a[n]);
		}
	} else if (x(e)) {
		if (e[Symbol.iterator]) i = Array.from(e, (e, n) => t(e, n, void 0, a && a[n]));
		else {
			let n = Object.keys(e);
			i = Array(n.length);
			for (let r = 0, o = n.length; r < o; r++) {
				let o = n[r];
				i[r] = t(e[o], o, r, a && a[r]);
			}
		}
	} else i = [];
	return n && (n[r] = i), i;
}
function ha(e, t) {
	for (let n = 0; n < t.length; n++) {
		let r = t[n];
		if (p(r)) for (let t = 0; t < r.length; t++) e[r[t].name] = r[t].fn;
		else r && (e[r.name] = r.key ? (...e) => {
			let t = r.fn(...e);
			return t && (t.key = r.key), t;
		} : r.fn);
	}
	return e;
}
function ga(e, t, n, r, i, a) {
	if (n ??= {}, dr.ce || dr.parent && Li(dr.parent) && dr.parent.ce) {
		let e = a != null && n.key == null ? l({}, n, { key: a }) : n, i = Object.keys(e).length > 0;
		return t !== "default" && (e.name = t), H(), W(V, null, [K("slot", e, r && r())], i ? -2 : 64);
	}
	let o = e[t];
	o && o._c && (o._d = !1);
	let s = ds.length;
	H();
	let c;
	try {
		let i = o && _a(o(n)), s = n.key || a || i && i.key;
		c = W(V, { key: (s && !b(s) ? s : `_${t}`) + (!i && r ? "_fb" : "") }, i || (r ? r() : []), i && e._ === 1 ? 64 : -2);
	} catch (e) {
		for (let e = ds.length; e > s; e--) ps();
		throw e;
	} finally {
		o && o._c && (o._d = !0);
	}
	return !i && c.scopeId && (c.slotScopeIds = [c.scopeId + "-s"]), c;
}
function _a(e) {
	return e.some((e) => !_s(e) || !(e.type === ls || e.type === V && !_a(e.children))) ? e : null;
}
function va(e, t) {
	let n = {};
	for (let r in e) n[t && /[A-Z]/.test(r) ? `on:${r}` : ae(r)] = e[r];
	return n;
}
var ya = (e) => e ? Bs(e) ? Qs(e) : ya(e.parent) : null, ba = /* @__PURE__ */ l(/* @__PURE__ */ Object.create(null), {
	$: (e) => e,
	$el: (e) => e.vnode.el,
	$data: (e) => e.data,
	$props: (e) => e.props,
	$attrs: (e) => e.attrs,
	$slots: (e) => e.slots,
	$refs: (e) => e.refs,
	$parent: (e) => ya(e.parent),
	$root: (e) => ya(e.root),
	$host: (e) => e.ce,
	$emit: (e) => e.emit,
	$options: (e) => Wa(e),
	$forceUpdate: (e) => e.f ||= () => {
		$n(e.update);
	},
	$nextTick: (e) => e.n ||= Zn.bind(e.proxy),
	$watch: (e) => Or.bind(e)
}), xa = (e, t) => e !== r && !e.__isScriptSetup && f(e, t), Sa = {
	get({ _: e }, t) {
		if (t === "__v_skip") return !0;
		let { ctx: n, setupState: i, data: a, props: o, accessCache: s, type: c, appContext: l } = e;
		if (t[0] !== "$") {
			let e = s[t];
			if (e !== void 0) switch (e) {
				case 1: return i[t];
				case 2: return a[t];
				case 4: return n[t];
				case 3: return o[t];
			}
			else if (xa(i, t)) return s[t] = 1, i[t];
			else if (a !== r && f(a, t)) return s[t] = 2, a[t];
			else if (f(o, t)) return s[t] = 3, o[t];
			else if (n !== r && f(n, t)) return s[t] = 4, n[t];
			else za && (s[t] = 0);
		}
		let u = ba[t], d, p;
		if (u) return t === "$attrs" && ft(e.attrs, "get", ""), u(e);
		if ((d = c.__cssModules) && (d = d[t])) return d;
		if (n !== r && f(n, t)) return s[t] = 4, n[t];
		if (p = l.config.globalProperties, f(p, t)) return p[t];
	},
	set({ _: e }, t, n) {
		let { data: i, setupState: a, ctx: o } = e;
		return xa(a, t) ? (a[t] = n, !0) : i !== r && f(i, t) ? (i[t] = n, !0) : f(e.props, t) || t[0] === "$" && t.slice(1) in e ? !1 : (o[t] = n, !0);
	},
	has({ _: { data: e, setupState: t, accessCache: n, ctx: i, appContext: a, props: o, type: s } }, c) {
		let l;
		return !!(n[c] || e !== r && c[0] !== "$" && f(e, c) || xa(t, c) || f(o, c) || f(i, c) || f(ba, c) || f(a.config.globalProperties, c) || (l = s.__cssModules) && l[c]);
	},
	defineProperty(e, t, n) {
		return n.get == null ? f(n, "value") && this.set(e, t, n.value, null) : e._.accessCache[t] = 0, Reflect.defineProperty(e, t, n);
	}
}, Ca = /* @__PURE__ */ l({}, Sa, {
	get(e, t) {
		if (t !== Symbol.unscopables) return Sa.get(e, t, e);
	},
	has(e, t) {
		return t[0] !== "_" && !pe(t);
	}
});
function wa() {
	return null;
}
function Ta() {
	return null;
}
function Ea(e) {}
function Da(e) {}
function Oa() {
	return null;
}
function ka() {}
function Aa(e, t) {
	return null;
}
function ja() {
	return Na("useSlots").slots;
}
function Ma() {
	return Na("useAttrs").attrs;
}
function Na(e) {
	let t = Fs();
	return t.setupContext ||= Zs(t);
}
function Pa(e) {
	return p(e) ? e.reduce((e, t) => (e[t] = null, e), {}) : e;
}
function Fa(e, t) {
	let n = Pa(e);
	for (let e in t) {
		if (e.startsWith("__skip")) continue;
		let r = n[e];
		r ? p(r) || v(r) ? r = n[e] = {
			type: r,
			default: t[e]
		} : r.default = t[e] : r === null && (r = n[e] = { default: t[e] }), r && t[`__skip_${e}`] && (r.skipFactory = !0);
	}
	return n;
}
function Ia(e, t) {
	return !e || !t ? e || t : p(e) && p(t) ? e.concat(t) : l({}, Pa(e), Pa(t));
}
function La(e, t) {
	let n = {};
	for (let r in e) t.includes(r) || Object.defineProperty(n, r, {
		enumerable: !0,
		get: () => e[r]
	});
	return n;
}
function Ra(e) {
	let t = Fs(), n = Vs, r = e();
	zs(), n && Ls(!1);
	let i = () => {
		Rs(t), n && Ls(!0);
	}, a = () => {
		Fs() !== t && t.scope.off(), zs(), n && Ls(!1);
	};
	return S(r) && (r = r.catch((e) => {
		throw i(), Promise.resolve().then(() => Promise.resolve().then(a)), e;
	})), [r, () => {
		i(), Promise.resolve().then(a);
	}];
}
var za = !0;
function Ba(e) {
	let t = Wa(e), n = e.proxy, r = e.ctx;
	za = !1, t.beforeCreate && Ha(t.beforeCreate, e, "bc");
	let { data: i, computed: o, methods: s, watch: c, provide: l, inject: u, created: d, beforeMount: f, mounted: m, beforeUpdate: h, updated: g, activated: _, deactivated: y, beforeDestroy: b, beforeUnmount: S, destroyed: C, unmounted: w, render: T, renderTracked: E, renderTriggered: D, errorCaptured: ee, serverPrefetch: te, expose: ne, inheritAttrs: O, components: re, directives: k, filters: ie } = t;
	if (u && Va(u, r, null), s) for (let e in s) {
		let t = s[e];
		v(t) && (r[e] = t.bind(n));
	}
	if (i) {
		let t = i.call(n, n);
		x(t) && (e.data = /* @__PURE__ */ Zt(t));
	}
	if (za = !0, o) for (let e in o) {
		let t = o[e], i = X({
			get: v(t) ? t.bind(n, n) : v(t.get) ? t.get.bind(n, n) : a,
			set: !v(t) && v(t.set) ? t.set.bind(n) : a
		});
		Object.defineProperty(r, e, {
			enumerable: !0,
			configurable: !0,
			get: () => i.value,
			set: (e) => i.value = e
		});
	}
	if (c) for (let e in c) Ua(c[e], r, n, e);
	if (l) {
		let e = v(l) ? l.call(n) : l;
		Reflect.ownKeys(e).forEach((t) => {
			yr(t, e[t]);
		});
	}
	d && Ha(d, e, "c");
	function ae(e, t) {
		p(t) ? t.forEach((t) => e(t.bind(n))) : t && e(t.bind(n));
	}
	if (ae(Zi, f), ae(Qi, m), ae($i, h), ae(ea, g), ae(Ui, _), ae(Wi, y), ae(oa, ee), ae(aa, E), ae(ia, D), ae(ta, S), ae(na, w), ae(ra, te), p(ne)) {
		if (ne.length) {
			let t = e.exposed ||= {};
			ne.forEach((e) => {
				Object.defineProperty(t, e, {
					get: () => n[e],
					set: (t) => n[e] = t,
					enumerable: !0
				});
			});
		} else e.exposed ||= {};
	}
	T && e.render === a && (e.render = T), O != null && (e.inheritAttrs = O), re && (e.components = re), k && (e.directives = k), te && si(e);
}
function Va(e, t, n = a) {
	p(e) && (e = Ya(e));
	for (let n in e) {
		let r = e[n], i;
		i = x(r) ? "default" in r ? br(r.from || n, r.default, !0) : br(r.from || n) : br(r), /* @__PURE__ */ dn(i) ? Object.defineProperty(t, n, {
			enumerable: !0,
			configurable: !0,
			get: () => i.value,
			set: (e) => i.value = e
		}) : t[n] = i;
	}
}
function Ha(e, t, n) {
	Vn(p(e) ? e.map((e) => e.bind(t.proxy)) : e.bind(t.proxy), t, n);
}
function Ua(e, t, n, r) {
	let i = r.includes(".") ? kr(n, r) : () => n[r];
	if (y(e)) {
		let n = t[e];
		v(n) && z(i, n);
	} else if (v(e)) z(i, e.bind(n));
	else if (x(e)) {
		if (p(e)) e.forEach((e) => Ua(e, t, n, r));
		else {
			let r = v(e.handler) ? e.handler.bind(n) : t[e.handler];
			v(r) && z(i, r, e);
		}
	}
}
function Wa(e) {
	let t = e.type, { mixins: n, extends: r } = t, { mixins: i, optionsCache: a, config: { optionMergeStrategies: o } } = e.appContext, s = a.get(t), c;
	return s ? c = s : !i.length && !n && !r ? c = t : (c = {}, i.length && i.forEach((e) => Ga(c, e, o, !0)), Ga(c, t, o)), x(t) && a.set(t, c), c;
}
function Ga(e, t, n, r = !1) {
	let { mixins: i, extends: a } = t;
	a && Ga(e, a, n, !0), i && i.forEach((t) => Ga(e, t, n, !0));
	for (let i in t) if (!(r && i === "expose")) {
		let r = Ka[i] || n && n[i];
		e[i] = r ? r(e[i], t[i]) : t[i];
	}
	return e;
}
var Ka = {
	data: qa,
	props: Qa,
	emits: Qa,
	methods: Za,
	computed: Za,
	beforeCreate: Xa,
	created: Xa,
	beforeMount: Xa,
	mounted: Xa,
	beforeUpdate: Xa,
	updated: Xa,
	beforeDestroy: Xa,
	beforeUnmount: Xa,
	destroyed: Xa,
	unmounted: Xa,
	activated: Xa,
	deactivated: Xa,
	errorCaptured: Xa,
	serverPrefetch: Xa,
	components: Za,
	directives: Za,
	watch: $a,
	provide: qa,
	inject: Ja
};
function qa(e, t) {
	return t ? e ? function() {
		return l(v(e) ? e.call(this, this) : e, v(t) ? t.call(this, this) : t);
	} : t : e;
}
function Ja(e, t) {
	return Za(Ya(e), Ya(t));
}
function Ya(e) {
	if (p(e)) {
		let t = {};
		for (let n = 0; n < e.length; n++) t[e[n]] = e[n];
		return t;
	}
	return e;
}
function Xa(e, t) {
	return e ? [...new Set([].concat(e, t))] : t;
}
function Za(e, t) {
	return e ? l(/* @__PURE__ */ Object.create(null), e, t) : t;
}
function Qa(e, t) {
	return e ? p(e) && p(t) ? [.../* @__PURE__ */ new Set([...e, ...t])] : l(/* @__PURE__ */ Object.create(null), Pa(e), Pa(t ?? {})) : t;
}
function $a(e, t) {
	if (!e) return t;
	if (!t) return e;
	let n = l(/* @__PURE__ */ Object.create(null), e);
	for (let r in t) n[r] = Xa(e[r], t[r]);
	return n;
}
function eo() {
	return {
		app: null,
		config: {
			isNativeTag: o,
			performance: !1,
			globalProperties: {},
			optionMergeStrategies: {},
			errorHandler: void 0,
			warnHandler: void 0,
			compilerOptions: {}
		},
		mixins: [],
		components: {},
		directives: {},
		provides: /* @__PURE__ */ Object.create(null),
		optionsCache: /* @__PURE__ */ new WeakMap(),
		propsCache: /* @__PURE__ */ new WeakMap(),
		emitsCache: /* @__PURE__ */ new WeakMap()
	};
}
var to = 0;
function no(e, t) {
	return function(n, r = null) {
		v(n) || (n = l({}, n)), r != null && !x(r) && (r = null);
		let i = eo(), a = /* @__PURE__ */ new WeakSet(), o = [], s = !1, c = i.app = {
			_uid: to++,
			_component: n,
			_props: r,
			_container: null,
			_context: i,
			_instance: null,
			version: ac,
			get config() {
				return i.config;
			},
			set config(e) {},
			use(e, ...t) {
				return a.has(e) || (e && v(e.install) ? (a.add(e), e.install(c, ...t)) : v(e) && (a.add(e), e(c, ...t))), c;
			},
			mixin(e) {
				return i.mixins.includes(e) || i.mixins.push(e), c;
			},
			component(e, t) {
				return t ? (i.components[e] = t, c) : i.components[e];
			},
			directive(e, t) {
				return t ? (i.directives[e] = t, c) : i.directives[e];
			},
			mount(a, o, l) {
				if (!s) {
					let u = c._ceVNode || K(n, r);
					return u.appContext = i, l === !0 ? l = "svg" : l === !1 && (l = void 0), o && t ? t(u, a) : e(u, a, l), s = !0, c._container = a, a.__vue_app__ = c, Qs(u.component);
				}
			},
			onUnmount(e) {
				o.push(e);
			},
			unmount() {
				s && (Vn(o, c._instance, 16), e(null, c._container), delete c._container.__vue_app__);
			},
			provide(e, t) {
				return i.provides[e] = t, c;
			},
			runWithContext(e) {
				let t = ro;
				ro = c;
				try {
					return e();
				} finally {
					ro = t;
				}
			}
		};
		return c;
	};
}
var ro = null;
function io(e, t, n = r) {
	let i = Fs(), a = O(t), o = k(t), s = ao(e, a), c = vn((s, c) => {
		let l, u = r, d;
		return Er(() => {
			let t = e[a];
			oe(l, t) && (l = t, c());
		}), {
			get() {
				return s(), n.get ? n.get(l) : l;
			},
			set(e) {
				let s = n.set ? n.set(e) : e;
				if (!oe(s, l) && !(u !== r && oe(e, u))) return;
				let f = i.vnode.props, p = !!(f && (t in f || a in f || o in f) && (`onUpdate:${t}` in f || `onUpdate:${a}` in f || `onUpdate:${o}` in f));
				p || (l = e, c()), i.emit(`update:${t}`, s), oe(e, u) && (oe(e, s) && !oe(s, d) || p && u !== r && !oe(s, l)) && c(), u = e, d = s;
			}
		};
	});
	return c[Symbol.iterator] = () => {
		let e = 0;
		return { next() {
			return e < 2 ? {
				value: e++ ? s || r : c,
				done: !1
			} : { done: !0 };
		} };
	}, c;
}
var ao = (e, t) => t === "modelValue" || t === "model-value" ? e.modelModifiers : e[`${t}Modifiers`] || e[`${O(t)}Modifiers`] || e[`${k(t)}Modifiers`];
function oo(e, t, ...n) {
	if (e.isUnmounted) return;
	let i = e.vnode.props || r, a = n, o = t.startsWith("update:"), s = o && ao(i, t.slice(7));
	s && (s.trim && (a = n.map((e) => y(e) ? e.trim() : e)), s.number && (a = a.map(le)));
	let c, l = i[c = ae(t)] || i[c = ae(O(t))];
	!l && o && (l = i[c = ae(k(t))]), l && Vn(l, e, 6, a);
	let u = i[c + "Once"];
	if (u) {
		if (!e.emitted) e.emitted = {};
		else if (e.emitted[c]) return;
		e.emitted[c] = !0, Vn(u, e, 6, a);
	}
}
var so = /* @__PURE__ */ new WeakMap();
function co(e, t, n = !1) {
	let r = n ? so : t.emitsCache, i = r.get(e);
	if (i !== void 0) return i;
	let a = e.emits, o = {}, s = !1;
	if (!v(e)) {
		let r = (e) => {
			let n = co(e, t, !0);
			n && (s = !0, l(o, n));
		};
		!n && t.mixins.length && t.mixins.forEach(r), e.extends && r(e.extends), e.mixins && e.mixins.forEach(r);
	}
	return !a && !s ? (x(e) && r.set(e, null), null) : (p(a) ? a.forEach((e) => o[e] = null) : l(o, a), x(e) && r.set(e, o), o);
}
function lo(e, t) {
	return !e || !s(t) ? !1 : (t = t.slice(2), t = t === "Once" ? t : t.replace(/Once$/, ""), f(e, t[0].toLowerCase() + t.slice(1)) || f(e, k(t)) || f(e, t));
}
function uo(e) {
	let { type: t, vnode: n, proxy: r, withProxy: i, propsOptions: [a], slots: o, attrs: s, emit: l, render: u, renderCache: d, props: f, data: p, setupState: m, ctx: h, inheritAttrs: g } = e, _ = pr(e), v, y;
	try {
		if (n.shapeFlag & 4) {
			let e = i || r, t = e;
			v = Es(u.call(t, e, d, f, m, p, h)), y = s;
		} else {
			let e = t;
			v = Es(e.length > 1 ? e(f, {
				attrs: s,
				slots: o,
				emit: l
			}) : e(f, null)), y = t.props ? s : po(s);
		}
	} catch (t) {
		ds.length = 0, Hn(t, e, 1), v = K(ls);
	}
	let b = v;
	if (y && g !== !1) {
		let e = Object.keys(y), { shapeFlag: t } = b;
		e.length && t & 7 && (a && e.some(c) && (y = mo(y, a)), b = ws(b, y, !1, !0));
	}
	return n.dirs && (b = ws(b, null, !1, !0), b.dirs = b.dirs ? b.dirs.concat(n.dirs) : n.dirs), n.transition && ni(Mr(b.type) && ti(b) || b, n.transition), v = b, pr(_), v;
}
function fo(e, t = !0) {
	let n;
	for (let t = 0; t < e.length; t++) {
		let r = e[t];
		if (_s(r)) {
			if (r.type !== ls || r.children === "v-if") {
				if (n) return;
				n = r;
			}
		} else return;
	}
	return n;
}
var po = (e) => {
	let t;
	for (let n in e) (n === "class" || n === "style" || s(n)) && ((t ||= {})[n] = e[n]);
	return t;
}, mo = (e, t) => {
	let n = {};
	for (let r in e) c(r) && r.slice(9) in t || (n[r] = e[r]);
	return n;
};
function ho(e, t, n) {
	let { props: r, children: i, component: a } = e, { props: o, children: s, patchFlag: c } = t, l = a.emitsOptions;
	if (t.dirs || t.transition) return !0;
	if (n && c >= 0) {
		if (c & 1024) return !0;
		if (c & 16) return r ? go(r, o, l) : !!o;
		if (c & 8) {
			let e = t.dynamicProps;
			for (let t = 0; t < e.length; t++) {
				let n = e[t];
				if (_o(o, r, n) && !lo(l, n)) return !0;
			}
		}
	} else return (i || s) && (!s || !s.$stable) ? !0 : r === o ? !1 : r ? !o || go(r, o, l) : !!o;
	return !1;
}
function go(e, t, n) {
	let r = Object.keys(t);
	if (r.length !== Object.keys(e).length) return !0;
	for (let i = 0; i < r.length; i++) {
		let a = r[i];
		if (!f(e, a) || _o(t, e, a) && !lo(n, a)) return !0;
	}
	return !1;
}
function _o(e, t, n) {
	let r = e[n], i = t[n];
	return n === "style" && x(r) && x(i) ? !Te(r, i) : r !== i;
}
function vo({ vnode: e, parent: t, suspense: n }, r) {
	for (; t;) {
		let n = t.subTree;
		if (n.suspense && n.suspense.activeBranch === e && (n.suspense.vnode.el = n.el = r, e = n), n === e) (e = t.vnode).el = r, t = t.parent;
		else break;
	}
	n && n.activeBranch === e && (n.vnode.el = r);
}
var yo = {}, bo = () => Object.create(yo), xo = (e) => Object.getPrototypeOf(e) === yo;
function So(e, t, n, r = !1) {
	let i = {}, a = bo();
	e.propsDefaults = /* @__PURE__ */ Object.create(null), wo(e, t, i, a);
	for (let t in e.propsOptions[0]) t in i || (i[t] = void 0);
	e.props = n ? r ? i : /* @__PURE__ */ Qt(i) : e.type.props ? i : a, e.attrs = a;
}
function Co(e, t, n, r) {
	let { props: i, attrs: a, vnode: { patchFlag: o } } = e, s = /* @__PURE__ */ sn(i), [c] = e.propsOptions, l = !1;
	if ((r || o > 0) && !(o & 16)) {
		if (o & 8) {
			let n = e.vnode.dynamicProps;
			for (let r = 0; r < n.length; r++) {
				let o = n[r];
				if (lo(e.emitsOptions, o)) continue;
				let u = t[o];
				if (c) {
					if (f(a, o)) u !== a[o] && (a[o] = u, l = !0);
					else {
						let t = O(o);
						i[t] = To(c, s, t, u, e, !1);
					}
				} else u !== a[o] && (a[o] = u, l = !0);
			}
		}
	} else {
		wo(e, t, i, a) && (l = !0);
		let r;
		for (let a in s) t && (f(t, a) || (r = k(a)) !== a && f(t, r)) || (c ? n && (n[a] !== void 0 || n[r] !== void 0) && (i[a] = To(c, s, a, void 0, e, !0)) : delete i[a]);
		if (a !== s) for (let e in a) t && f(t, e) || (delete a[e], l = !0);
	}
	l && pt(e.attrs, "set", "");
}
function wo(e, t, n, i) {
	let [a, o] = e.propsOptions, s = !1, c;
	if (t) for (let r in t) {
		if (ee(r)) continue;
		let l = t[r], u;
		a && f(a, u = O(r)) ? !o || !o.includes(u) ? n[u] = l : (c ||= {})[u] = l : lo(e.emitsOptions, r) || r in i && l === i[r] || (i[r] = l, s = !0);
	}
	if (o) {
		let t = /* @__PURE__ */ sn(n), i = c || r;
		for (let r = 0; r < o.length; r++) {
			let s = o[r];
			n[s] = To(a, t, s, i[s], e, !f(i, s));
		}
	}
	return s;
}
function To(e, t, n, r, i, a) {
	let o = e[n];
	if (o != null) {
		let e = f(o, "default");
		if (e && r === void 0) {
			let e = o.default;
			if (o.type !== Function && !o.skipFactory && v(e)) {
				let { propsDefaults: a } = i;
				if (n in a) r = a[n];
				else {
					let o = Rs(i);
					r = a[n] = e.call(null, t), o();
				}
			} else r = e;
			i.ce && i.ce._setProp(n, r);
		}
		o[0] && (a && !e ? r = !1 : o[1] && (r === "" || r === k(n)) && (r = !0));
	}
	return r;
}
var Eo = /* @__PURE__ */ new WeakMap();
function Do(e, t, n = !1) {
	let a = n ? Eo : t.propsCache, o = a.get(e);
	if (o) return o;
	let s = e.props, c = {}, u = [], d = !1;
	if (!v(e)) {
		let r = (e) => {
			d = !0;
			let [n, r] = Do(e, t, !0);
			l(c, n), r && u.push(...r);
		};
		!n && t.mixins.length && t.mixins.forEach(r), e.extends && r(e.extends), e.mixins && e.mixins.forEach(r);
	}
	if (!s && !d) return x(e) && a.set(e, i), i;
	if (p(s)) for (let e = 0; e < s.length; e++) {
		let t = O(s[e]);
		Oo(t) && (c[t] = r);
	}
	else if (s) for (let e in s) {
		let t = O(e);
		if (Oo(t)) {
			let n = s[e], r = c[t] = p(n) || v(n) ? { type: n } : l({}, n), i = r.type, a = !1, o = !0;
			if (p(i)) for (let e = 0; e < i.length; ++e) {
				let t = i[e], n = v(t) && t.name;
				if (n === "Boolean") {
					a = !0;
					break;
				}
				n === "String" && (o = !1);
			}
			else a = v(i) && i.name === "Boolean";
			r[0] = a, r[1] = o, (a || f(r, "default")) && u.push(t);
		}
	}
	let m = [c, u];
	return x(e) && a.set(e, m), m;
}
function Oo(e) {
	return e[0] !== "$" && !ee(e);
}
var ko = (e) => e === "_" || e === "_ctx" || e === "$stable", Ao = (e) => p(e) ? e.map(Es) : [Es(e)], jo = (e, t, n) => {
	if (t._n) return t;
	let r = R((...e) => Ao(t(...e)), n);
	return r._c = !1, r;
}, Mo = (e, t, n) => {
	let r = e._ctx;
	for (let n in e) {
		if (ko(n)) continue;
		let i = e[n];
		if (v(i)) t[n] = jo(n, i, r);
		else if (i != null) {
			let e = Ao(i);
			t[n] = () => e;
		}
	}
}, No = (e, t) => {
	let n = Ao(t);
	e.slots.default = () => n;
}, Po = (e, t, n) => {
	for (let r in t) (n || !ko(r)) && (e[r] = t[r]);
}, Fo = (e, t, n) => {
	let r = e.slots = bo();
	if (e.vnode.shapeFlag & 32) {
		let e = t._;
		e ? (Po(r, t, n), n && ce(r, "_", e, !0)) : Mo(t, r);
	} else t && No(e, t);
}, Io = (e, t, n) => {
	let { vnode: i, slots: a } = e, o = !0, s = r;
	if (i.shapeFlag & 32) {
		let e = t._;
		e ? n && e === 1 ? o = !1 : Po(a, t, n) : (o = !t.$stable, Mo(t, a)), s = t;
	} else t && (No(e, t), s = { default: 1 });
	if (o) for (let e in a) !ko(e) && s[e] == null && delete a[e];
}, Lo = as;
function Ro(e) {
	return Bo(e);
}
function zo(e) {
	return Bo(e, yi);
}
function Bo(e, t) {
	let n = fe();
	n.__VUE__ = !0;
	let { insert: o, remove: s, patchProp: c, createElement: l, createText: u, createComment: d, setText: f, setElementText: p, parentNode: m, nextSibling: h, setScopeId: g = a, insertStaticContent: _ } = e, v = (e, t, n, r = null, a = null, o = null, s = void 0, c = null, l = !!t.dynamicChildren) => {
		if (e === t) return;
		e && !vs(e, t) && (r = j(e), A(e, a, o, !0), e = null), t.patchFlag === -2 && (l = !1, t.dynamicChildren = null), t.dynamicChildren && e && e.dynamicChildren && e.dynamicChildren.hasOnce && (t.dynamicChildren === i && (t.dynamicChildren = []), t.dynamicChildren.hasOnce = !0);
		let { type: u, ref: d, shapeFlag: f } = t;
		switch (u) {
			case cs:
				y(e, t, n, r);
				break;
			case ls:
				b(e, t, n, r);
				break;
			case us:
				e ?? x(t, n, r, s);
				break;
			case V:
				re(e, t, n, r, a, o, s, c, l);
				break;
			default: f & 1 ? w(e, t, n, r, a, o, s, c, l) : f & 6 ? k(e, t, n, r, a, o, s, c, l) : (f & 64 || f & 128) && u.process(e, t, n, r, a, o, s, c, l, ye);
		}
		d != null && a ? di(d, e && e.ref, o, t || e, !t) : d == null && e && e.ref != null && di(e.ref, null, o, e, !0);
	}, y = (e, t, n, r) => {
		if (e == null) o(t.el = u(t.children), n, r);
		else {
			let n = t.el = e.el;
			t.children !== e.children && f(n, t.children);
		}
	}, b = (e, t, n, r) => {
		e == null ? o(t.el = d(t.children || ""), n, r) : t.el = e.el;
	}, x = (e, t, n, r) => {
		[e.el, e.anchor] = _(e.children, t, n, r, e.el, e.anchor);
	}, S = ({ el: e, anchor: t }, n, r) => {
		let i;
		for (; e && e !== t;) i = h(e), o(e, n, r), e = i;
		o(t, n, r);
	}, C = ({ el: e, anchor: t }) => {
		let n;
		for (; e && e !== t;) n = h(e), s(e), e = n;
		s(t);
	}, w = (e, t, n, r, i, a, o, s, c) => {
		if (t.type === "svg" ? o = "svg" : t.type === "math" && (o = "mathml"), e == null) T(t, n, r, i, a, o, s, c);
		else {
			let n = e.el && e.el._isVueCE ? e.el : null;
			try {
				n && n._beginPatch(), te(e, t, i, a, o, s, c);
			} finally {
				n && n._endPatch();
			}
		}
	}, T = (e, t, n, r, i, a, s, u) => {
		let d, f, { props: m, shapeFlag: h, transition: g, dirs: _ } = e;
		if (d = e.el = l(e.type, a, m && m.is, m), h & 8 ? p(d, e.children) : h & 16 && D(e.children, d, null, r, i, Vo(e, a), s, u), _ && vr(e, null, r, "created"), E(d, e, e.scopeId, s, r), m) {
			for (let e in m) e !== "value" && !ee(e) && c(d, e, null, m[e], a, r);
			"value" in m && c(d, "value", null, m.value, a), (f = m.onVnodeBeforeMount) && ks(f, r, e);
		}
		_ && vr(e, null, r, "beforeMount");
		let v = Uo(i, g);
		v && g.beforeEnter(d), o(d, t, n), ((f = m && m.onVnodeMounted) || v || _) && Lo(() => {
			try {
				f && ks(f, r, e), v && g.enter(d), _ && vr(e, null, r, "mounted");
			} finally {}
		}, i);
	}, E = (e, t, n, r, i) => {
		if (n && g(e, n), r) for (let t = 0; t < r.length; t++) g(e, r[t]);
		if (i) {
			let n = i.subTree;
			if (t === n || Yo(n.type) && (n.ssContent === t || n.ssFallback === t)) {
				let t = i.vnode;
				E(e, t, t.scopeId, t.slotScopeIds, i.parent);
			}
		}
	}, D = (e, t, n, r, i, a, o, s, c = 0) => {
		for (let l = c; l < e.length; l++) {
			let c = e[l] = s ? Ds(e[l]) : Es(e[l]);
			v(null, c, t, n, r, i, a, o, s);
		}
	}, te = (e, t, n, i, a, o, s) => {
		let l = t.el = e.el, { patchFlag: u, dynamicChildren: d, dirs: f } = t;
		u |= e.patchFlag & 16;
		let m = e.props || r, h = t.props || r, g;
		if (n && Ho(n, !1), (g = h.onVnodeBeforeUpdate) && ks(g, n, t, e), f && vr(t, e, n, "beforeUpdate"), n && Ho(n, !0), d && (!e.dynamicChildren || e.dynamicChildren.length !== d.length) && (u = 0, s = !1, d = null), (m.innerHTML && h.innerHTML == null || m.textContent && h.textContent == null) && p(l, ""), d ? ne(e.dynamicChildren, d, l, n, i, Vo(t, a), o) : s || le(e, t, l, null, n, i, Vo(t, a), o, !1), u > 0) {
			if (u & 16) O(l, m, h, n, a);
			else if (u & 2 && m.class !== h.class && c(l, "class", null, h.class, a), u & 4 && c(l, "style", m.style, h.style, a), u & 8) {
				let e = t.dynamicProps;
				for (let t = 0; t < e.length; t++) {
					let r = e[t], i = m[r], o = h[r];
					(o !== i || r === "value") && c(l, r, i, o, a, n);
				}
			}
			u & 1 && e.children !== t.children && p(l, t.children);
		} else !s && d == null && O(l, m, h, n, a);
		((g = h.onVnodeUpdated) || f) && Lo(() => {
			g && ks(g, n, t, e), f && vr(t, e, n, "updated");
		}, i);
	}, ne = (e, t, n, r, i, a, o) => {
		for (let s = 0; s < t.length; s++) {
			let c = e[s], l = t[s], u = c.el || Jo(c), d = u && (c.type === V || !vs(c, l) || c.shapeFlag & 198) ? m(u) : n;
			v(c, l, d, null, r, i, a, o, !0);
		}
	}, O = (e, t, n, i, a) => {
		if (t !== n) {
			if (t !== r) for (let r in t) !ee(r) && !(r in n) && c(e, r, t[r], null, a, i);
			for (let r in n) {
				if (ee(r)) continue;
				let o = n[r], s = t[r];
				o !== s && r !== "value" && c(e, r, s, o, a, i);
			}
			"value" in n && c(e, "value", t.value, n.value, a);
		}
	}, re = (e, t, n, r, i, a, s, c, l) => {
		let d = t.el = e ? e.el : u(""), f = t.anchor = e ? e.anchor : u(""), { patchFlag: p, dynamicChildren: m, slotScopeIds: h } = t;
		h && (c = c ? c.concat(h) : h), e == null ? (o(d, n, r), o(f, n, r), D(t.children || [], n, f, i, a, s, c, l)) : p > 0 && p & 64 && m && e.dynamicChildren && e.dynamicChildren.length === m.length ? (ne(e.dynamicChildren, m, n, i, a, s, c), (t.key != null || i && t === i.subTree) && Wo(e, t, !0)) : le(e, t, n, f, i, a, s, c, l);
	}, k = (e, t, n, r, i, a, o, s, c) => {
		t.slotScopeIds = s, e == null ? t.shapeFlag & 512 ? i.ctx.activate(t, n, r, o, c) : ie(t, n, r, i, a, o, c) : ae(e, t, c);
	}, ie = (e, t, n, r, i, a, o) => {
		let s = e.component = Ns(e, r, i);
		if (Bi(e) && (s.ctx.renderer = ye), Hs(s, !1, o), s.asyncDep) {
			if (i && i.registerDep(s, oe, o, a), !e.el) {
				let r = s.subTree = K(ls);
				b(null, r, t, n), e.placeholder = r.el;
			}
		} else oe(s, e, t, n, i, a, o);
	}, ae = (e, t, n) => {
		let r = t.component = e.component;
		if (ho(e, t, n)) {
			if (r.asyncDep && !r.asyncResolved) {
				t.el = e.el, t.placeholder = e.placeholder, ce(r, t, n);
				return;
			}
			r.next = t, r.update();
		} else t.el = e.el, t.placeholder = e.placeholder, r.vnode = t;
	}, oe = (e, t, n, r, i, a, o) => {
		let s = () => {
			if (e.isMounted) {
				let { next: t, bu: n, u: r, parent: s, vnode: c } = e;
				{
					let n = Ko(e);
					if (n) {
						t && (t.el = c.el, ce(e, t, o)), n.asyncDep.then(() => {
							Lo(() => {
								e.isUnmounted || l();
							}, i);
						});
						return;
					}
				}
				let u = t, d;
				Ho(e, !1), t ? (t.el = c.el, ce(e, t, o)) : t = c, n && se(n), (d = t.props && t.props.onVnodeBeforeUpdate) && ks(d, s, t, c), Ho(e, !0);
				let f = uo(e), p = e.subTree;
				e.subTree = f, v(p, f, m(p.el), j(p), e, i, a), t.el = f.el, u === null && vo(e, f.el), r && Lo(r, i), (d = t.props && t.props.onVnodeUpdated) && Lo(() => ks(d, s, t, c), i);
			} else {
				let o, { el: s, props: c } = t, { bm: l, m: u, parent: d, root: f, type: p } = e, m = Li(t);
				if (Ho(e, !1), l && se(l), !m && (o = c && c.onVnodeBeforeMount) && ks(o, d, t), Ho(e, !0), s && xe) {
					let t = () => {
						e.subTree = uo(e), xe(s, e.subTree, e, i, null);
					};
					m && p.__asyncHydrate ? p.__asyncHydrate(s, e, t) : t();
				} else {
					f.ce && f.ce._hasShadowRoot() && f.ce._injectChildStyle(p, e.parent ? e.parent.type : void 0);
					let o = e.subTree = uo(e);
					v(null, o, n, r, e, i, a), t.el = o.el;
				}
				if (u && Lo(u, i), !m && (o = c && c.onVnodeMounted)) {
					let e = t;
					Lo(() => ks(o, d, e), i);
				}
				(t.shapeFlag & 256 || d && Li(d.vnode) && d.vnode.shapeFlag & 256) && e.a && Lo(e.a, i), e.isMounted = !0, t = n = r = null;
			}
		};
		e.scope.on();
		let c = e.effect = new Re(s);
		e.scope.off();
		let l = e.update = c.run.bind(c), u = e.job = c.runIfDirty.bind(c);
		u.i = e, u.id = e.uid, c.scheduler = () => $n(u), Ho(e, !0), l();
	}, ce = (e, t, n) => {
		t.component = e;
		let r = e.vnode.props;
		e.vnode = t, e.next = null, Co(e, t.props, r, n), Io(e, t.children, n), tt(), nr(e), nt();
	}, le = (e, t, n, r, i, a, o, s, c = !1) => {
		let l = e && e.children, u = e ? e.shapeFlag : 0, d = t.children, { patchFlag: f, shapeFlag: m } = t;
		if (f > 0) {
			if (f & 128) {
				de(l, d, n, r, i, a, o, s, c);
				return;
			}
			if (f & 256) {
				ue(l, d, n, r, i, a, o, s, c);
				return;
			}
		}
		m & 8 ? (u & 16 && _e(l, i, a), d !== l && p(n, d)) : u & 16 ? m & 16 ? de(l, d, n, r, i, a, o, s, c) : _e(l, i, a, !0) : (u & 8 && p(n, ""), m & 16 && D(d, n, r, i, a, o, s, c));
	}, ue = (e, t, n, r, a, o, s, c, l) => {
		e ||= i, t ||= i;
		let u = e.length, d = t.length, f = Math.min(u, d), p = 0;
		for (; p < f; p++) {
			let r = t[p] = l ? Ds(t[p]) : Es(t[p]);
			v(e[p], r, n, null, a, o, s, c, l);
		}
		u > d ? _e(e, a, o, !0, !1, f) : D(t, n, r, a, o, s, c, l, f);
	}, de = (e, t, n, r, a, o, s, c, l) => {
		let u = 0, d = t.length, f = e.length - 1, p = d - 1;
		for (; u <= f && u <= p;) {
			let r = e[u], i = t[u] = l ? Ds(t[u]) : Es(t[u]);
			if (vs(r, i)) v(r, i, n, null, a, o, s, c, l);
			else break;
			u++;
		}
		for (; u <= f && u <= p;) {
			let r = e[f], i = t[p] = l ? Ds(t[p]) : Es(t[p]);
			if (vs(r, i)) v(r, i, n, null, a, o, s, c, l);
			else break;
			f--, p--;
		}
		if (u > f) {
			if (u <= p) {
				let e = p + 1, i = e < d ? t[e].el : r;
				for (; u <= p;) v(null, t[u] = l ? Ds(t[u]) : Es(t[u]), n, i, a, o, s, c, l), u++;
			}
		} else if (u > p) for (; u <= f;) A(e[u], a, o, !0), u++;
		else {
			let m = u, h = u, g = /* @__PURE__ */ new Map();
			for (u = h; u <= p; u++) {
				let e = t[u] = l ? Ds(t[u]) : Es(t[u]);
				e.key != null && g.set(e.key, u);
			}
			let _, y = 0, b = p - h + 1, x = !1, S = 0, C = Array(b);
			for (u = 0; u < b; u++) C[u] = 0;
			for (u = m; u <= f; u++) {
				let r = e[u];
				if (y >= b) {
					A(r, a, o, !0);
					continue;
				}
				let i;
				if (r.key != null) i = g.get(r.key);
				else for (_ = h; _ <= p; _++) if (C[_ - h] === 0 && vs(r, t[_])) {
					i = _;
					break;
				}
				i === void 0 ? A(r, a, o, !0) : (C[i - h] = u + 1, i >= S ? S = i : x = !0, v(r, t[i], n, null, a, o, s, c, l), y++);
			}
			let w = x ? Go(C) : i;
			for (_ = w.length - 1, u = b - 1; u >= 0; u--) {
				let e = h + u, i = t[e], f = t[e + 1], p = e + 1 < d ? f.el || Jo(f) : r;
				C[u] === 0 ? v(null, i, n, p, a, o, s, c, l) : x && (_ < 0 || u !== w[_] ? pe(i, n, p, 2) : _--);
			}
		}
	}, pe = (e, t, n, r, i = null) => {
		let { el: a, type: c, transition: l, children: u, shapeFlag: d } = e;
		if (d & 6) pe(e.component.subTree, t, n, r);
		else if (d & 128) e.suspense.move(t, n, r);
		else if (d & 64) c.move(e, t, n, ye);
		else if (c === V) {
			o(a, t, n);
			for (let e = 0; e < u.length; e++) pe(u[e], t, n, r);
			o(e.anchor, t, n);
		} else if (c === us) S(e, t, n);
		else if (r !== 2 && d & 1 && l) {
			if (r === 0) l.persisted && !a[Wr] ? o(a, t, n) : (l.beforeEnter(a), o(a, t, n), Lo(() => l.enter(a), i));
			else {
				let { leave: r, delayLeave: i, afterLeave: c } = l, u = () => {
					e.ctx.isUnmounted ? s(a) : o(a, t, n);
				}, d = () => {
					let e = a._isLeaving || !!a[Wr];
					a._isLeaving && a[Wr](!0), l.persisted && !e ? u() : r(a, () => {
						u(), c && c();
					});
				};
				i ? i(a, u, d) : d();
			}
		} else o(a, t, n);
	}, A = (e, t, n, r = !1, i = !1) => {
		let { type: a, props: o, ref: s, children: c, dynamicChildren: l, shapeFlag: u, patchFlag: d, dirs: f, cacheIndex: p, memo: m } = e;
		if ((d === -2 || l && l.hasOnce) && (i = !1), s != null && (tt(), di(s, null, n, e, !0), nt()), p == null || e.ctx && e.ctx !== t || (t.renderCache[p] = void 0), u & 256) {
			t.ctx.deactivate(e);
			return;
		}
		let h = u & 1 && f, g = !Li(e), _;
		if (g && (_ = o && o.onVnodeBeforeUnmount) && ks(_, t, e), u & 6) ge(e.component, n, r);
		else {
			if (u & 128) {
				e.suspense.unmount(n, r);
				return;
			}
			h && vr(e, null, t, "beforeUnmount"), u & 64 ? e.type.remove(e, t, n, ye, r) : l && !l.hasOnce && (a !== V || d > 0 && d & 64) ? _e(l, t, n, !1, !0) : (a === V && d & 384 || !i && u & 16) && _e(c, t, n), r && me(e);
		}
		let v = m != null && p == null;
		(g && (_ = o && o.onVnodeUnmounted) || h || v) && Lo(() => {
			_ && ks(_, t, e), h && vr(e, null, t, "unmounted"), v && (e.el = null);
		}, n);
	}, me = (e) => {
		let { type: t, el: n, anchor: r, transition: i } = e, a = t === V;
		if (a && !i) {
			he(n, r);
			return;
		}
		if (t === us) {
			C(e), i && !i.persisted && i.afterLeave && i.afterLeave();
			return;
		}
		let o = a ? ii(e) : e, c = () => {
			a ? m(n) && he(n, r) : s(n), i && !i.persisted && i.afterLeave && i.afterLeave();
		};
		if (o && o.shapeFlag & 1 && i && !i.persisted) {
			let { leave: e, delayLeave: t } = i, n = o.el, r = () => e(n, c);
			t ? t(n, c, r) : r();
		} else c();
	}, he = (e, t) => {
		let n;
		for (; e !== t;) n = h(e), s(e), e = n;
		s(t);
	}, ge = (e, t, n) => {
		let { bum: r, scope: i, job: a, subTree: o, um: s, m: c, a: l } = e;
		qo(c), qo(l), r && se(r), i.stop(), a ? (a.flags |= 8, A(o, e, t, n)) : e.vnode.el && o && (o.transition = e.vnode.transition, A(o, e, t, n)), s && Lo(s, t), Lo(() => {
			e.isUnmounted = !0;
		}, t);
	}, _e = (e, t, n, r = !1, i = !1, a = 0) => {
		for (let o = a; o < e.length; o++) A(e[o], t, n, r, i);
	}, j = (e) => {
		if (e.shapeFlag & 6) return j(e.component.subTree);
		if (e.shapeFlag & 128) return e.suspense.next();
		let t = h(e.anchor || e.el), n = t && t[jr];
		return n ? h(n) : t;
	}, ve = (e, t, n) => {
		ar(() => {
			e == null ? t._vnode && A(t._vnode, null, null, !0) : v(t._vnode || null, e, t, null, null, null, n), t._vnode = e;
		}, e && t._vnode ? void 0 : e && e.component ? e.component.uid : Ms());
	}, ye = {
		p: v,
		um: A,
		m: pe,
		r: me,
		mt: ie,
		mc: D,
		pc: le,
		pbc: ne,
		n: j,
		o: e
	}, be, xe;
	return t && ([be, xe] = t(ye)), {
		render: ve,
		hydrate: be,
		createApp: no(ve, be)
	};
}
function Vo({ type: e, props: t }, n) {
	return n === "svg" && e === "foreignObject" || n === "mathml" && e === "annotation-xml" && t && t.encoding && t.encoding.includes("html") ? void 0 : n;
}
function Ho({ effect: e, job: t }, n) {
	n ? (e.flags |= 32, t.flags |= 4) : (e.flags &= -33, t.flags &= -5);
}
function Uo(e, t) {
	return (!e || e && !e.pendingBranch) && t && !t.persisted;
}
function Wo(e, t, n = !1) {
	let r = e.children, i = t.children;
	if (p(r) && p(i)) for (let e = 0; e < r.length; e++) {
		let t = r[e], a = i[e];
		a.shapeFlag & 1 && !a.dynamicChildren && ((a.patchFlag <= 0 || a.patchFlag === 32) && (a = i[e] = Ds(i[e]), a.el = t.el), !n && a.patchFlag !== -2 && Wo(t, a)), a.type === cs && (a.patchFlag === -1 && (a = i[e] = Ds(a)), a.el = t.el), a.type === ls && !a.el && (a.el = t.el);
	}
}
function Go(e) {
	let t = e.slice(), n = [0], r, i, a, o, s, c = e.length;
	for (r = 0; r < c; r++) {
		let c = e[r];
		if (c !== 0) {
			if (i = n[n.length - 1], e[i] < c) {
				t[r] = i, n.push(r);
				continue;
			}
			for (a = 0, o = n.length - 1; a < o;) s = a + o >> 1, e[n[s]] < c ? a = s + 1 : o = s;
			c < e[n[a]] && (a > 0 && (t[r] = n[a - 1]), n[a] = r);
		}
	}
	for (a = n.length, o = n[a - 1]; a-- > 0;) n[a] = o, o = t[o];
	return n;
}
function Ko(e) {
	let t = e.subTree.component;
	if (t) return t.asyncDep && !t.asyncResolved ? t : Ko(t);
}
function qo(e) {
	if (e) for (let t = 0; t < e.length; t++) e[t].flags |= 8;
}
function Jo(e) {
	if (e.placeholder) return e.placeholder;
	let t = e.component;
	return t ? Jo(t.subTree) : null;
}
var Yo = (e) => e.__isSuspense, Xo = 0, Zo = {
	name: "Suspense",
	__isSuspense: !0,
	process(e, t, n, r, i, a, o, s, c, l) {
		if (e == null) $o(t, n, r, i, a, o, s, c, l);
		else {
			if (a && a.deps > 0 && !e.suspense.isInFallback && !a.isHydrating) {
				t.suspense = e.suspense, t.suspense.vnode = t, t.el = e.el;
				return;
			}
			es(e, t, n, r, i, o, s, c, l);
		}
	},
	hydrate: ns,
	normalize: rs
};
function Qo(e, t) {
	let n = e.props && e.props[t];
	v(n) && n();
}
function $o(e, t, n, r, i, a, o, s, c) {
	let { p: l, o: { createElement: u } } = c, d = u("div"), f = e.suspense = ts(e, i, r, t, d, n, a, o, s, c);
	l(null, f.pendingBranch = e.ssContent, d, null, r, f, a, o), f.deps > 0 ? (Qo(e, "onPending"), Qo(e, "onFallback"), l(null, e.ssFallback, t, n, r, null, a, o), os(f, e.ssFallback)) : f.resolve(!1, !0);
}
function es(e, t, n, r, i, a, o, s, { p: c, um: l, o: { createElement: u } }) {
	let d = t.suspense = e.suspense;
	d.vnode = t, t.el = e.el;
	let f = t.ssContent, p = t.ssFallback, { activeBranch: m, pendingBranch: h, isInFallback: g, isHydrating: _ } = d;
	if (h) d.pendingBranch = f, vs(h, f) ? (d.deps++, c(h, f, _ ? n : d.hiddenContainer, null, i, d, a, o, s), d.deps--, d.deps <= 0 ? d.resolve() : g && !_ && !d.isFallbackMountPending && (c(m, p, n, r, i, null, a, o, s), os(d, p))) : (d.pendingId = Xo++, _ ? (d.isHydrating = !1, d.activeBranch = h) : l(h, i, d), d.deps = 0, d.effects.length = 0, d.hiddenContainer = u("div"), g ? (c(null, f, d.hiddenContainer, null, i, d, a, o, s), d.deps <= 0 ? d.resolve() : d.isFallbackMountPending || (c(m, p, n, r, i, null, a, o, s), os(d, p))) : m && vs(m, f) ? (c(m, f, n, r, i, d, a, o, s), d.resolve(!0)) : (c(null, f, d.hiddenContainer, null, i, d, a, o, s), d.deps <= 0 && d.resolve()));
	else if (m && vs(m, f)) c(m, f, n, r, i, d, a, o, s), os(d, f);
	else if (Qo(t, "onPending"), d.pendingBranch = f, d.pendingId = f.shapeFlag & 512 ? f.component.suspenseId : Xo++, c(null, f, d.hiddenContainer, null, i, d, a, o, s), d.deps <= 0) d.resolve();
	else {
		let { timeout: e, pendingId: t } = d;
		e > 0 ? setTimeout(() => {
			d.pendingId === t && d.fallback(p);
		}, e) : e === 0 && d.fallback(p);
	}
}
function ts(e, t, n, r, i, a, o, s, c, l, u = !1) {
	let { p: d, m: f, um: p, n: m, o: { parentNode: h, remove: g } } = l, _, v = ss(e);
	v && t && t.pendingBranch && (_ = t.pendingId, t.deps++);
	let y = e.props ? ue(e.props.timeout) : void 0, b = a, x = {
		vnode: e,
		parent: t,
		parentComponent: n,
		namespace: o,
		container: r,
		hiddenContainer: i,
		deps: 0,
		pendingId: Xo++,
		timeout: typeof y == "number" ? y : -1,
		activeBranch: null,
		isFallbackMountPending: !1,
		pendingBranch: null,
		isInFallback: !u,
		isHydrating: u,
		isUnmounted: !1,
		effects: [],
		resolve(e = !1, n = !1) {
			let { vnode: r, activeBranch: i, pendingBranch: o, pendingId: s, effects: c, parentComponent: l, container: u, isInFallback: d } = x, g = !1;
			if (x.isHydrating) x.isHydrating = !1;
			else if (!e) {
				g = i && o.transition && o.transition.mode === "out-in";
				let e = !1;
				g && (i.transition.afterLeave = () => {
					s === x.pendingId && (f(o, u, a === b && !e ? m(i) : a, 0), tr(c), d && r.ssFallback && (r.ssFallback.el = null));
				}), i && !x.isFallbackMountPending && (h(i.el) === u && (a = m(i), e = !0), p(i, l, x, !0), !g && d && r.ssFallback && Lo(() => r.ssFallback.el = null, x)), g || f(o, u, a, 0);
			}
			x.isFallbackMountPending = !1, os(x, o), x.pendingBranch = null, x.isInFallback = !1;
			let y = x.parent, S = !1;
			for (; y;) {
				if (y.pendingBranch) {
					for (let e = 0; e < c.length; e++) y.effects.push(c[e]);
					S = !0;
					break;
				}
				y = y.parent;
			}
			!S && !g && tr(c), x.effects = [], v && t && t.pendingBranch && _ === t.pendingId && (_ = void 0, t.deps--, t.deps === 0 && !n && t.resolve()), Qo(r, "onResolve");
		},
		fallback(e) {
			if (!x.pendingBranch) return;
			let { vnode: t, activeBranch: n, parentComponent: r, container: i, namespace: a } = x;
			Qo(t, "onFallback");
			let o = m(n), l = () => {
				if (x.isFallbackMountPending = !1, !x.isInFallback) return;
				let e = x.vnode.ssFallback;
				d(null, e, i, o, r, null, a, s, c), os(x, e);
			}, u = e.transition && e.transition.mode === "out-in";
			u && (x.isFallbackMountPending = !0, n.transition.afterLeave = l), x.isInFallback = !0, p(n, r, null, !0), u || l();
		},
		move(e, t, n) {
			x.activeBranch && f(x.activeBranch, e, t, n), x.container = e;
		},
		next() {
			return x.activeBranch && m(x.activeBranch);
		},
		registerDep(e, t, n, r) {
			let i = !!x.pendingBranch;
			i && x.deps++;
			let a = e.vnode.el;
			e.asyncDep.catch((t) => {
				Hn(t, e, 0);
			}).then((o) => {
				if (e.isUnmounted || x.isUnmounted || x.pendingId !== e.suspenseId) return;
				if (zs(), !e.scope.active) {
					i && --x.deps === 0 && x.resolve();
					return;
				}
				e.asyncResolved = !0;
				let { vnode: s } = e;
				Ws(e, o, !1), a && (s.el = a);
				let c = !a && e.subTree.el;
				t(e, s, h(a || e.subTree.el), a ? null : m(e.subTree), x, r, n), c && (s.placeholder = null, g(c)), vo(e, s.el), i && --x.deps === 0 && x.resolve();
			});
		},
		unmount(e, t) {
			x.isUnmounted = !0, x.activeBranch && p(x.activeBranch, n, e, t), x.pendingBranch && p(x.pendingBranch, n, e, t);
		}
	};
	return x;
}
function ns(e, t, n, r, i, a, o, s, c) {
	let l = t.suspense = ts(t, r, n, e.parentNode, document.createElement("div"), null, i, a, o, s, !0), u = c(e, l.pendingBranch = t.ssContent, n, l, a, o);
	return l.deps === 0 && l.resolve(!1, !0), u;
}
function rs(e) {
	let { shapeFlag: t, children: n } = e, r = t & 32;
	e.ssContent = is(r ? n.default : n), e.ssFallback = r ? is(n.fallback) : K(ls);
}
function is(e) {
	let t;
	if (v(e)) {
		let n = ms && e._c;
		n && (e._d = !1, H()), e = e(), n && (e._d = !0, t = fs, ps());
	}
	return p(e) && (e = fo(e)), e = Es(e), t && !e.dynamicChildren && (e.dynamicChildren = t.filter((t) => t !== e)), e;
}
function as(e, t) {
	t && t.pendingBranch ? p(e) ? t.effects.push(...e) : t.effects.push(e) : tr(e);
}
function os(e, t) {
	e.activeBranch = t;
	let { vnode: n, parentComponent: r } = e, i = t.el;
	for (; !i && t.component;) t = t.component.subTree, i = t.el;
	n.el = i, r && r.subTree === n && (r.vnode.el = i, vo(r, i));
}
function ss(e) {
	let t = e.props && e.props.suspensible;
	return t != null && t !== !1;
}
var V = /* @__PURE__ */ Symbol.for("v-fgt"), cs = /* @__PURE__ */ Symbol.for("v-txt"), ls = /* @__PURE__ */ Symbol.for("v-cmt"), us = /* @__PURE__ */ Symbol.for("v-stc"), ds = [], fs = null;
function H(e = !1) {
	ds.push(fs = e ? null : []);
}
function ps() {
	ds.pop(), fs = ds[ds.length - 1] || null;
}
var ms = 1;
function hs(e, t = !1) {
	ms += e, e < 0 && fs && t && (fs.hasOnce = !0);
}
function gs(e) {
	return e.dynamicChildren = ms > 0 ? fs || i : null, ps(), ms > 0 && fs && fs.push(e), e;
}
function U(e, t, n, r, i, a) {
	return gs(G(e, t, n, r, i, a, !0));
}
function W(e, t, n, r, i) {
	return gs(K(e, t, n, r, i, !0));
}
function _s(e) {
	return e ? e.__v_isVNode === !0 : !1;
}
function vs(e, t) {
	return e.type === t.type && e.key === t.key;
}
function ys(e) {}
var bs = ({ key: e }) => e ?? null, xs = ({ ref: e, ref_key: t, ref_for: n }) => (typeof e == "number" && (e = "" + e), e == null ? null : y(e) || /* @__PURE__ */ dn(e) || v(e) ? {
	i: dr,
	r: e,
	k: t,
	f: !!n
} : e);
function G(e, t = null, n = null, r = 0, i = null, a = e === V ? 0 : 1, o = !1, s = !1) {
	let c = {
		__v_isVNode: !0,
		__v_skip: !0,
		type: e,
		props: t,
		key: t && bs(t),
		ref: t && xs(t),
		scopeId: fr,
		slotScopeIds: null,
		children: n,
		component: null,
		suspense: null,
		ssContent: null,
		ssFallback: null,
		dirs: null,
		transition: null,
		el: null,
		anchor: null,
		target: null,
		targetStart: null,
		targetAnchor: null,
		staticCount: 0,
		shapeFlag: a,
		patchFlag: r,
		dynamicProps: i,
		dynamicChildren: null,
		appContext: null,
		ctx: dr
	};
	return s ? (Os(c, n), a & 128 && e.normalize(c)) : n && (c.shapeFlag |= y(n) ? 8 : 16), ms > 0 && !o && fs && (c.patchFlag > 0 || a & 6) && c.patchFlag !== 32 && fs.push(c), c;
}
var K = Ss;
function Ss(e, t = null, n = null, r = 0, i = null, a = !1) {
	if (e && e !== la || (e = ls), _s(e)) {
		let r = ws(e, t, !0);
		return n && Os(r, n), ms > 0 && !a && fs && (r.shapeFlag & 6 ? fs[fs.indexOf(e)] = r : fs.push(r)), r.patchFlag = -2, r;
	}
	if (ec(e) && (e = e.__vccOpts), t) {
		t = Cs(t);
		let { class: e, style: n } = t;
		e && !y(e) && (t.class = j(e)), x(n) && (/* @__PURE__ */ on(n) && !p(n) && (n = l({}, n)), t.style = A(n));
	}
	let o = y(e) ? 1 : Yo(e) ? 128 : Mr(e) ? 64 : x(e) ? 4 : v(e) ? 2 : 0;
	return G(e, t, n, r, i, o, a, !0);
}
function Cs(e) {
	return e ? /* @__PURE__ */ on(e) || xo(e) ? l({}, e) : e : null;
}
function ws(e, t, n = !1, r = !1) {
	let { props: i, ref: a, patchFlag: o, children: s, transition: c } = e, l = t ? Y(i || {}, t) : i, u = {
		__v_isVNode: !0,
		__v_skip: !0,
		type: e.type,
		props: l,
		key: l && bs(l),
		ref: t && t.ref ? n && a ? p(a) ? a.concat(xs(t)) : [a, xs(t)] : xs(t) : a,
		scopeId: e.scopeId,
		slotScopeIds: e.slotScopeIds,
		children: s,
		target: e.target,
		targetStart: e.targetStart,
		targetAnchor: e.targetAnchor,
		staticCount: e.staticCount,
		shapeFlag: e.shapeFlag,
		patchFlag: t && e.type !== V ? o === -1 ? 16 : o | 16 : o,
		dynamicProps: e.dynamicProps,
		dynamicChildren: e.dynamicChildren,
		appContext: e.appContext,
		dirs: e.dirs,
		transition: c,
		component: e.component,
		suspense: e.suspense,
		ssContent: e.ssContent && ws(e.ssContent),
		ssFallback: e.ssFallback && ws(e.ssFallback),
		placeholder: e.placeholder,
		el: e.el,
		anchor: e.anchor,
		ctx: e.ctx,
		ce: e.ce,
		cacheIndex: e.cacheIndex
	};
	return c && r && ni(u, c.clone(u)), u;
}
function q(e = " ", t = 0) {
	return K(cs, null, e, t);
}
function Ts(e, t) {
	let n = K(us, null, e);
	return n.staticCount = t, n;
}
function J(e = "", t = !1) {
	return t ? (H(), W(ls, null, e)) : K(ls, null, e);
}
function Es(e) {
	return e == null || typeof e == "boolean" ? K(ls) : p(e) ? K(V, null, e.slice()) : _s(e) ? Ds(e) : K(cs, null, String(e));
}
function Ds(e) {
	return e.el === null && e.patchFlag !== -1 || e.memo ? e : ws(e);
}
function Os(e, t) {
	let n = 0, { shapeFlag: r } = e;
	if (t == null) t = null;
	else if (p(t)) n = 16;
	else if (typeof t == "object") {
		if (r & 65) {
			let n = t.default;
			n && (n._c && (n._d = !1), Os(e, n()), n._c && (n._d = !0));
			return;
		}
		{
			n = 32;
			let r = t._;
			!r && !xo(t) ? t._ctx = dr : r === 3 && dr && (dr.slots._ === 1 ? t._ = 1 : (t._ = 2, e.patchFlag |= 1024));
		}
	} else if (v(t)) {
		if (r & 65) {
			Os(e, { default: t });
			return;
		}
		t = {
			default: t,
			_ctx: dr
		}, n = 32;
	} else t = String(t), r & 64 ? (n = 16, t = [q(t)]) : n = 8;
	e.children = t, e.shapeFlag |= n;
}
function Y(...e) {
	let t = {};
	for (let n = 0; n < e.length; n++) {
		let r = e[n];
		for (let e in r) if (e === "class") t.class !== r.class && (t.class = j([t.class, r.class]));
		else if (e === "style") t.style = A([t.style, r.style]);
		else if (s(e)) {
			let n = t[e], i = r[e];
			i && n !== i && !(p(n) && n.includes(i)) ? t[e] = n ? [].concat(n, i) : i : i == null && n == null && !c(e) && (t[e] = i);
		} else e !== "" && (t[e] = r[e]);
	}
	return t;
}
function ks(e, t, n, r = null) {
	Vn(e, t, 7, [n, r]);
}
var As = eo(), js = 0;
function Ms() {
	return js;
}
function Ns(e, t, n) {
	let i = e.type, a = (t ? t.appContext : e.appContext) || As, o = {
		uid: js++,
		vnode: e,
		type: i,
		parent: t,
		appContext: a,
		root: null,
		next: null,
		subTree: null,
		effect: null,
		update: null,
		job: null,
		scope: new Me(!0),
		render: null,
		proxy: null,
		exposed: null,
		exposeProxy: null,
		withProxy: null,
		provides: t ? t.provides : Object.create(a.provides),
		ids: t ? t.ids : [
			"",
			0,
			0
		],
		accessCache: null,
		renderCache: [],
		components: null,
		directives: null,
		propsOptions: Do(i, a),
		emitsOptions: co(i, a),
		emit: null,
		emitted: null,
		propsDefaults: r,
		inheritAttrs: i.inheritAttrs,
		ctx: r,
		data: r,
		props: r,
		attrs: r,
		slots: r,
		refs: r,
		setupState: r,
		setupContext: null,
		suspense: n,
		suspenseId: n ? n.pendingId : 0,
		asyncDep: null,
		asyncResolved: !1,
		isMounted: !1,
		isUnmounted: !1,
		isDeactivated: !1,
		bc: null,
		c: null,
		bm: null,
		m: null,
		bu: null,
		u: null,
		um: null,
		bum: null,
		da: null,
		a: null,
		rtg: null,
		rtc: null,
		ec: null,
		sp: null
	};
	return o.ctx = { _: o }, o.root = t ? t.root : o, o.emit = oo.bind(null, o), e.ce && e.ce(o), o;
}
var Ps = null, Fs = () => Ps || dr, Is, Ls;
{
	let e = fe(), t = (t, n) => {
		let r;
		return (r = e[t]) || (r = e[t] = []), r.push(n), (e) => {
			r.length > 1 ? r.forEach((t) => t(e)) : r[0](e);
		};
	};
	Is = t("__VUE_INSTANCE_SETTERS__", (e) => Ps = e), Ls = t("__VUE_SSR_SETTERS__", (e) => Vs = e);
}
var Rs = (e) => {
	let t = Ps;
	return Is(e), e.scope.on(), () => {
		e.scope.off(), Is(t);
	};
}, zs = () => {
	Ps && Ps.scope.off(), Is(null);
};
function Bs(e) {
	return e.vnode.shapeFlag & 4;
}
var Vs = !1;
function Hs(e, t = !1, n = !1) {
	t && Ls(t);
	let { props: r, children: i } = e.vnode, a = Bs(e);
	So(e, r, a, t), Fo(e, i, n || t);
	let o = a ? Us(e, t) : void 0;
	return t && Ls(!1), o;
}
function Us(e, t) {
	let n = e.type;
	e.accessCache = /* @__PURE__ */ Object.create(null), e.proxy = new Proxy(e.ctx, Sa);
	let { setup: r } = n;
	if (r) {
		tt();
		let n = e.setupContext = r.length > 1 ? Zs(e) : null, i = Rs(e), a = Bn(r, e, 0, [e.props, n]), o = S(a);
		if (nt(), i(), (o || e.sp) && !Li(e) && si(e), o) {
			if (a.then(zs, zs), t) return a.then((n) => {
				Ls(!0);
				try {
					Ws(e, n, t);
				} finally {
					Ls(!1);
				}
			}).catch((t) => {
				Hn(t, e, 0);
			});
			e.asyncDep = a;
		} else Ws(e, a, t);
	} else Ys(e, t);
}
function Ws(e, t, n) {
	v(t) ? e.type.__ssrInlineRender ? e.ssrRender = t : e.render = t : x(t) && (e.setupState = gn(t)), Ys(e, n);
}
var Gs, Ks;
function qs(e) {
	Gs = e, Ks = (e) => {
		e.render._rc && (e.withProxy = new Proxy(e.ctx, Ca));
	};
}
var Js = () => !Gs;
function Ys(e, t, n) {
	let r = e.type;
	if (!e.render) {
		if (!t && Gs && !r.render) {
			let t = r.template || Wa(e).template;
			if (t) {
				let { isCustomElement: n, compilerOptions: i } = e.appContext.config, { delimiters: a, compilerOptions: o } = r, s = l(l({
					isCustomElement: n,
					delimiters: a
				}, i), o);
				r.render = Gs(t, s);
			}
		}
		e.render = r.render || a, Ks && Ks(e);
	}
	{
		let t = Rs(e);
		tt();
		try {
			Ba(e);
		} finally {
			nt(), t();
		}
	}
}
var Xs = { get(e, t) {
	return ft(e, "get", ""), e[t];
} };
function Zs(e) {
	return {
		attrs: new Proxy(e.attrs, Xs),
		slots: e.slots,
		emit: e.emit,
		expose: (t) => {
			e.exposed = t || {};
		}
	};
}
function Qs(e) {
	return e.exposed ? e.exposeProxy ||= new Proxy(gn(cn(e.exposed)), {
		get(t, n) {
			if (n in t) return t[n];
			if (n in ba) return ba[n](e);
		},
		has(e, t) {
			return t in e || t in ba;
		}
	}) : e.proxy;
}
function $s(e, t = !0) {
	return v(e) ? e.displayName || e.name : e.name || t && e.__name;
}
function ec(e) {
	return v(e) && "__vccOpts" in e;
}
var X = (e, t) => /* @__PURE__ */ wn(e, t, Vs);
function tc(e, t, n) {
	try {
		hs(-1);
		let r = arguments.length;
		return r === 2 ? x(t) && !p(t) ? _s(t) ? K(e, null, [t]) : K(e, t) : K(e, null, t) : (r > 3 ? n = Array.prototype.slice.call(arguments, 2) : r === 3 && _s(n) && (n = [n]), K(e, t, n));
	} finally {
		hs(1);
	}
}
function nc() {}
function rc(e, t, n, r) {
	let i = n[r];
	if (i && ic(i, e)) return i;
	let a = t();
	return a.memo = e.slice(), a.cacheIndex = r, n[r] = a;
}
function ic(e, t) {
	let n = e.memo;
	if (n.length != t.length) return !1;
	for (let e = 0; e < n.length; e++) if (oe(n[e], t[e])) return !1;
	return ms > 0 && fs && fs.push(e), !0;
}
var ac = "3.5.44", oc = a, sc = zn, cc = cr, lc = ur, uc = {
	createComponentInstance: Ns,
	setupComponent: Hs,
	renderComponentRoot: uo,
	setCurrentRenderingInstance: pr,
	isVNode: _s,
	normalizeVNode: Es,
	getComponentPublicInstance: Qs,
	ensureValidVNode: _a,
	pushWarningContext: Fn,
	popWarningContext: In
}, dc = void 0, fc = typeof window < "u" && window.trustedTypes;
if (fc) try {
	dc = /* @__PURE__ */ fc.createPolicy("vue", { createHTML: (e) => e });
} catch {}
var pc = dc ? (e) => dc.createHTML(e) : (e) => e, mc = "http://www.w3.org/2000/svg", hc = "http://www.w3.org/1998/Math/MathML", gc = typeof document < "u" ? document : null, _c = gc && /* @__PURE__ */ gc.createElement("template"), vc = {
	insert: (e, t, n) => {
		t.insertBefore(e, n || null);
	},
	remove: (e) => {
		let t = e.parentNode;
		t && t.removeChild(e);
	},
	createElement: (e, t, n, r) => {
		let i = t === "svg" ? gc.createElementNS(mc, e) : t === "mathml" ? gc.createElementNS(hc, e) : n ? gc.createElement(e, { is: n }) : gc.createElement(e);
		return e === "select" && r && r.multiple != null && i.setAttribute("multiple", r.multiple), i;
	},
	createText: (e) => gc.createTextNode(e),
	createComment: (e) => gc.createComment(e),
	setText: (e, t) => {
		e.nodeValue = t;
	},
	setElementText: (e, t) => {
		e.textContent = t;
	},
	parentNode: (e) => e.parentNode,
	nextSibling: (e) => e.nextSibling,
	querySelector: (e) => gc.querySelector(e),
	setScopeId(e, t) {
		e.setAttribute(t, "");
	},
	insertStaticContent(e, t, n, r, i, a) {
		let o = n ? n.previousSibling : t.lastChild;
		if (i && (i === a || i.nextSibling)) for (; t.insertBefore(i.cloneNode(!0), n), i !== a && (i = i.nextSibling););
		else {
			_c.innerHTML = pc(r === "svg" ? `<svg>${e}</svg>` : r === "mathml" ? `<math>${e}</math>` : e);
			let i = _c.content;
			if (r === "svg" || r === "mathml") {
				let e = i.firstChild;
				for (; e.firstChild;) i.appendChild(e.firstChild);
				i.removeChild(e);
			}
			t.insertBefore(i, n);
		}
		return [o ? o.nextSibling : t.firstChild, n ? n.previousSibling : t.lastChild];
	}
}, yc = "transition", bc = "animation", xc = /* @__PURE__ */ Symbol("_vtc"), Sc = {
	name: String,
	type: String,
	css: {
		type: Boolean,
		default: !0
	},
	duration: [
		String,
		Number,
		Object
	],
	enterFromClass: String,
	enterActiveClass: String,
	enterToClass: String,
	appearFromClass: String,
	appearActiveClass: String,
	appearToClass: String,
	leaveFromClass: String,
	leaveActiveClass: String,
	leaveToClass: String
}, Cc = /* @__PURE__ */ l({}, Jr, Sc), wc = /* @__PURE__ */ ((e) => (e.displayName = "Transition", e.props = Cc, e))((e, { slots: t }) => tc(Zr, Dc(e), t)), Tc = (e, t = []) => {
	p(e) ? e.forEach((e) => e(...t)) : e && e(...t);
}, Ec = (e) => e ? p(e) ? e.some((e) => e.length > 1) : e.length > 1 : !1;
function Dc(e) {
	let t = {};
	for (let n in e) n in Sc || (t[n] = e[n]);
	if (e.css === !1) return t;
	let { name: n = "v", type: r, duration: i, enterFromClass: a = `${n}-enter-from`, enterActiveClass: o = `${n}-enter-active`, enterToClass: s = `${n}-enter-to`, appearFromClass: c = a, appearActiveClass: u = o, appearToClass: d = s, leaveFromClass: f = `${n}-leave-from`, leaveActiveClass: p = `${n}-leave-active`, leaveToClass: m = `${n}-leave-to` } = e, h = Oc(i), g = h && h[0], _ = h && h[1], { onBeforeEnter: v, onEnter: y, onEnterCancelled: b, onLeave: x, onLeaveCancelled: S, onBeforeAppear: C = v, onAppear: w = y, onAppearCancelled: T = b } = t, E = (e, t, n, r) => {
		e._enterCancelled = r, jc(e, t ? d : s), jc(e, t ? u : o), n && n();
	}, D = (e, t) => {
		e._isLeaving = !1, jc(e, f), jc(e, m), jc(e, p), t && t();
	}, ee = (e) => (t, n) => {
		let i = e ? w : y, o = () => E(t, e, n);
		Tc(i, [t, o]), Mc(() => {
			jc(t, e ? c : a), Ac(t, e ? d : s), Ec(i) || Pc(t, r, g, o);
		});
	};
	return l(t, {
		onBeforeEnter(e) {
			Tc(v, [e]), Ac(e, a), Ac(e, o);
		},
		onBeforeAppear(e) {
			Tc(C, [e]), Ac(e, c), Ac(e, u);
		},
		onEnter: ee(!1),
		onAppear: ee(!0),
		onLeave(e, t) {
			e._isLeaving = !0;
			let n = () => D(e, t);
			Ac(e, f), e._enterCancelled ? (Ac(e, p), Rc(e)) : (Rc(e), Ac(e, p)), Mc(() => {
				e._isLeaving && (jc(e, f), Ac(e, m), Ec(x) || Pc(e, r, _, n));
			}), Tc(x, [e, n]);
		},
		onEnterCancelled(e) {
			E(e, !1, void 0, !0), Tc(b, [e]);
		},
		onAppearCancelled(e) {
			E(e, !0, void 0, !0), Tc(T, [e]);
		},
		onLeaveCancelled(e) {
			D(e), Tc(S, [e]);
		}
	});
}
function Oc(e) {
	if (e == null) return null;
	if (x(e)) return [kc(e.enter), kc(e.leave)];
	{
		let t = kc(e);
		return [t, t];
	}
}
function kc(e) {
	return ue(e);
}
function Ac(e, t) {
	t.split(/\s+/).forEach((t) => t && e.classList.add(t)), (e[xc] || (e[xc] = /* @__PURE__ */ new Set())).add(t);
}
function jc(e, t) {
	t.split(/\s+/).forEach((t) => t && e.classList.remove(t));
	let n = e[xc];
	n && (n.delete(t), n.size || (e[xc] = void 0));
}
function Mc(e) {
	requestAnimationFrame(() => {
		requestAnimationFrame(e);
	});
}
var Nc = 0;
function Pc(e, t, n, r) {
	let i = e._endId = ++Nc, a = () => {
		i === e._endId && r();
	};
	if (n != null) return setTimeout(a, n);
	let { type: o, timeout: s, propCount: c } = Fc(e, t);
	if (!o) return r();
	let l = o + "end", u = 0, d = () => {
		e.removeEventListener(l, f), a();
	}, f = (t) => {
		t.target === e && ++u >= c && d();
	};
	setTimeout(() => {
		u < c && d();
	}, s + 1), e.addEventListener(l, f);
}
function Fc(e, t) {
	let n = window.getComputedStyle(e), r = (e) => (n[e] || "").split(", "), i = r(`${yc}Delay`), a = r(`${yc}Duration`), o = Ic(i, a), s = r(`${bc}Delay`), c = r(`${bc}Duration`), l = Ic(s, c), u = null, d = 0, f = 0;
	t === yc ? o > 0 && (u = yc, d = o, f = a.length) : t === bc ? l > 0 && (u = bc, d = l, f = c.length) : (d = Math.max(o, l), u = d > 0 ? o > l ? yc : bc : null, f = u ? u === yc ? a.length : c.length : 0);
	let p = u === yc && /\b(?:transform|all)(?:,|$)/.test(r(`${yc}Property`).toString());
	return {
		type: u,
		timeout: d,
		propCount: f,
		hasTransform: p
	};
}
function Ic(e, t) {
	for (; e.length < t.length;) e = e.concat(e);
	return Math.max(...t.map((t, n) => Lc(t) + Lc(e[n])));
}
function Lc(e) {
	return e === "auto" ? 0 : Number(e.slice(0, -1).replace(",", ".")) * 1e3;
}
function Rc(e) {
	return (e ? e.ownerDocument : document).body.offsetHeight;
}
function zc(e, t, n) {
	let r = e[xc];
	r && (t = (t ? [t, ...r] : [...r]).join(" ")), t == null ? e.removeAttribute("class") : n ? e.setAttribute("class", t) : e.className = t;
}
var Bc = /* @__PURE__ */ Symbol("_vod"), Vc = /* @__PURE__ */ Symbol("_vsh"), Hc = {
	name: "show",
	beforeMount(e, { value: t }, { transition: n }) {
		e[Bc] = e.style.display === "none" ? "" : e.style.display, n && t ? n.beforeEnter(e) : Uc(e, t);
	},
	mounted(e, { value: t }, { transition: n }) {
		n && t && n.enter(e);
	},
	updated(e, { value: t, oldValue: n }, { transition: r }) {
		!t != !n && (r ? t ? (r.beforeEnter(e), Uc(e, !0), r.enter(e)) : r.leave(e, () => {
			Uc(e, !1);
		}) : Uc(e, t));
	},
	beforeUnmount(e, { value: t }) {
		Uc(e, t);
	}
};
function Uc(e, t) {
	e.style.display = t ? e[Bc] : "none", e[Vc] = !t;
}
function Wc() {
	Hc.getSSRProps = ({ value: e }) => {
		if (!e) return { style: { display: "none" } };
	};
}
var Gc = /* @__PURE__ */ Symbol("");
function Kc(e) {
	let t = Fs();
	if (!t) return;
	let n = t.ut = (n = e(t.proxy)) => {
		Array.from(document.querySelectorAll(`[data-v-owner="${t.uid}"]`)).forEach((e) => Jc(e, n));
	}, r = () => {
		let r = e(t.proxy);
		t.ce ? Jc(t.ce, r) : qc(t.subTree, r), n(r);
	};
	$i(() => {
		tr(r);
	}), Qi(() => {
		z(r, a, { flush: "post" });
		let e = new MutationObserver(r);
		e.observe(t.subTree.el.parentNode, { childList: !0 }), na(() => e.disconnect());
	});
}
function qc(e, t) {
	if (e.shapeFlag & 128) {
		let n = e.suspense;
		e = n.activeBranch, n.pendingBranch && !n.isHydrating && n.effects.push(() => {
			qc(n.activeBranch, t);
		});
	}
	for (; e.component;) e = e.component.subTree;
	if (e.shapeFlag & 1 && e.el) Jc(e.el, t);
	else if (e.type === V) e.children.forEach((e) => qc(e, t));
	else if (e.type === us) {
		let { el: n, anchor: r } = e;
		for (; n && (Jc(n, t), n !== r);) n = n.nextSibling;
	}
}
function Jc(e, t) {
	if (e.nodeType === 1) {
		let n = e.style, r = "";
		for (let e in t) {
			let i = Ae(t[e]);
			n.setProperty(`--${e}`, i), r += `--${e}: ${i};`;
		}
		n[Gc] = r;
	}
}
var Yc = /(?:^|;)\s*display\s*:/;
function Xc(e, t, n) {
	let r = e.style, i = y(n), a = !1;
	if (n && !i) {
		if (t) {
			if (y(t)) for (let e of t.split(";")) {
				let t = e.slice(0, e.indexOf(":")).trim();
				n[t] ?? Qc(r, t, "");
			}
			else for (let e in t) n[e] ?? Qc(r, e, "");
		}
		for (let i in n) {
			i === "display" && (a = !0);
			let o = n[i];
			o == null ? Qc(r, i, "") : nl(e, i, !y(t) && t ? t[i] : void 0, o) || Qc(r, i, o);
		}
	} else if (i) {
		if (t !== n) {
			let e = r[Gc];
			e && (n += ";" + e), r.cssText = n, a = Yc.test(n);
		}
	} else t && e.removeAttribute("style");
	Bc in e && (i && t === n || (e[Bc] = a ? r.display : ""), e[Vc] && (r.display = "none"));
}
var Zc = /\s*!important$/;
function Qc(e, t, n) {
	if (p(n)) n.forEach((n) => Qc(e, t, n));
	else if (n ??= "", t.startsWith("--")) Zc.test(n) ? e.setProperty(t, n.replace(Zc, ""), "important") : e.setProperty(t, n);
	else {
		let r = tl(e, t);
		Zc.test(n) ? e.setProperty(k(r), n.replace(Zc, ""), "important") : e[r] = n;
	}
}
var $c = [
	"Webkit",
	"Moz",
	"ms"
], el = {};
function tl(e, t) {
	let n = el[t];
	if (n) return n;
	let r = O(t);
	if (r !== "filter" && r in e) return el[t] = r;
	r = ie(r);
	for (let n = 0; n < $c.length; n++) {
		let i = $c[n] + r;
		if (i in e) return el[t] = i;
	}
	return t;
}
function nl(e, t, n, r) {
	return e.tagName === "TEXTAREA" && (t === "width" || t === "height") && y(r) && n === r;
}
var rl = "http://www.w3.org/1999/xlink";
function il(e, t, n, r, i, a = ye(t)) {
	r && t.startsWith("xlink:") ? n == null ? e.removeAttributeNS(rl, t.slice(6, t.length)) : e.setAttributeNS(rl, t, n) : n == null || a && !be(n) ? e.removeAttribute(t) : e.setAttribute(t, a ? "" : b(n) ? String(n) : n);
}
function al(e, t, n, r, i) {
	if (t === "innerHTML" || t === "textContent") {
		n != null && (e[t] = t === "innerHTML" ? pc(n) : n);
		return;
	}
	let a = e.tagName;
	if (t === "value" && a !== "PROGRESS" && !a.includes("-")) {
		let r = a === "OPTION" ? e.getAttribute("value") || "" : e.value, i = n == null ? e.type === "checkbox" ? "on" : "" : String(n);
		r === i && "_value" in e || (e.value = i), n ?? e.removeAttribute(t), e._value = n;
		return;
	}
	let o = !1;
	if (n === "" || n == null) {
		let r = typeof e[t];
		r === "boolean" ? n = be(n) : n == null && r === "string" ? (n = "", o = !0) : r === "number" && (n = 0, o = !0);
	}
	try {
		e[t] = n;
	} catch {}
	o && e.removeAttribute(i || t);
}
function ol(e, t, n, r) {
	e.addEventListener(t, n, r);
}
function sl(e, t, n, r) {
	e.removeEventListener(t, n, r);
}
var cl = /* @__PURE__ */ Symbol("_vei");
function ll(e, t, n, r, i = null) {
	let a = e[cl] || (e[cl] = {}), o = a[t];
	if (r && o) o.value = r;
	else {
		let [n, s] = fl(t);
		r ? ol(e, n, a[t] = gl(r, i), s) : o && (sl(e, n, o, s), a[t] = void 0);
	}
}
var ul = /(Once|Passive|Capture)$/, dl = /^on:?(?:Once|Passive|Capture)$/;
function fl(e) {
	let t, n;
	for (; (n = e.match(ul)) && !dl.test(e);) t ||= {}, e = e.slice(0, e.length - n[1].length), t[n[1].toLowerCase()] = !0;
	return [e[2] === ":" ? e.slice(3) : k(e.slice(2)), t];
}
var pl = 0, ml = /* @__PURE__ */ Promise.resolve(), hl = () => pl ||= (ml.then(() => pl = 0), Date.now());
function gl(e, t) {
	let n = (e) => {
		if (!e._vts) e._vts = Date.now();
		else if (e._vts <= n.attached) return;
		let r = n.value;
		if (p(r)) {
			let n = e.stopImmediatePropagation;
			e.stopImmediatePropagation = () => {
				n.call(e), e._stopped = !0;
			};
			let i = r.slice(), a = [e];
			for (let n = 0; n < i.length && !e._stopped; n++) {
				let e = i[n];
				e && Vn(e, t, 5, a);
			}
		} else Vn(r, t, 5, [e]);
	};
	return n.value = e, n.attached = hl(), n;
}
var _l = (e) => e.charCodeAt(0) === 111 && e.charCodeAt(1) === 110 && e.charCodeAt(2) > 96 && e.charCodeAt(2) < 123, vl = (e, t, n, r, i, a) => {
	let o = i === "svg";
	t === "class" ? zc(e, r, o) : t === "style" ? Xc(e, n, r) : s(t) ? c(t) || ll(e, t, n, r, a) : (t[0] === "." ? (t = t.slice(1), 1) : t[0] === "^" ? (t = t.slice(1), 0) : yl(e, t, r, o)) ? (al(e, t, r), e.tagName.includes("-") || t !== "value" && t !== "checked" && t !== "selected" || il(e, t, r, o, a, t !== "value")) : e._isVueCE && (bl(e, t) || e._def.__asyncLoader && (/[A-Z]/.test(t) || !y(r))) ? al(e, O(t), r, a, t) : (t === "true-value" ? e._trueValue = r : t === "false-value" && (e._falseValue = r), il(e, t, r, o));
};
function yl(e, t, n, r) {
	if (r) return !!(t === "innerHTML" || t === "textContent" || t in e && _l(t) && v(n));
	if (t === "spellcheck" || t === "draggable" || t === "translate" || t === "autocorrect" || t === "sandbox" && e.tagName === "IFRAME" || t === "form" || t === "list" && e.tagName === "INPUT" || t === "type" && e.tagName === "TEXTAREA") return !1;
	if (t === "width" || t === "height") {
		let t = e.tagName;
		if (t === "IMG" || t === "VIDEO" || t === "CANVAS" || t === "SOURCE") return !1;
	}
	return _l(t) && y(n) ? !1 : t in e;
}
function bl(e, t) {
	let n = e._def.props;
	if (!n) return !1;
	let r = O(t);
	return Array.isArray(n) ? n.some((e) => O(e) === r) : Object.keys(n).some((e) => O(e) === r);
}
var xl = {};
// @__NO_SIDE_EFFECTS__
function Sl(e, t, n) {
	let r = /* @__PURE__ */ ai(e, t);
	E(r) && (r = l({}, r, t));
	class i extends Tl {
		constructor(e) {
			super(r, e, n);
		}
	}
	return i.def = r, i;
}
var Cl = /* @__NO_SIDE_EFFECTS__ */ ((e, t) => /* @__PURE__ */ Sl(e, t, Su)), wl = typeof HTMLElement < "u" ? HTMLElement : class {}, Tl = class e extends wl {
	constructor(e, t = {}, n = xu) {
		super(), this._def = e, this._props = t, this._createApp = n, this._isVueCE = !0, this._instance = null, this._app = null, this._nonce = this._def.nonce, this._connected = !1, this._resolved = !1, this._patching = !1, this._dirty = !1, this._numberProps = null, this._styleChildren = /* @__PURE__ */ new WeakSet(), this._styleAnchors = /* @__PURE__ */ new WeakMap(), this._ob = null, this.shadowRoot && n !== xu ? this._root = this.shadowRoot : e.shadowRoot === !1 ? this._root = this : (this.attachShadow(l({}, e.shadowRootOptions, { mode: "open" })), this._root = this.shadowRoot);
	}
	connectedCallback() {
		if (!this.isConnected) return;
		!this.shadowRoot && !this._resolved && this._parseSlots(), this._connected = !0;
		let t = this;
		for (; t &&= t.assignedSlot || t.parentNode || t.host;) if (t instanceof e) {
			this._parent = t;
			break;
		}
		this._instance || (this._resolved ? this._mount(this._def) : t && t._pendingResolve ? this._pendingResolve = t._pendingResolve.then(() => {
			if (this._pendingResolve = void 0, this.isConnected) return this._resolveDef();
		}) : this._resolveDef());
	}
	_setParent(e = this._parent) {
		e && (this._instance.parent = e._instance, this._inheritParentContext(e));
	}
	_inheritParentContext(e = this._parent) {
		e && this._app && Object.setPrototypeOf(this._app._context.provides, e._instance.provides);
	}
	disconnectedCallback() {
		this._connected = !1, Zn(() => {
			this._connected || (this._ob &&= (this._ob.disconnect(), null), this._app && this._app.unmount(), this._instance && (this._instance.ce = void 0), this._app = this._instance = null, this._teleportTargets &&= (this._teleportTargets.clear(), void 0));
		});
	}
	_processMutations(e) {
		for (let t of e) this._setAttr(t.attributeName);
	}
	_resolveDef() {
		if (this._pendingResolve) return this._pendingResolve;
		for (let e = 0; e < this.attributes.length; e++) this._setAttr(this.attributes[e].name);
		this._ob = new MutationObserver(this._processMutations.bind(this)), this._ob.observe(this, { attributes: !0 });
		let e = (e, t = !1) => {
			this._resolved = !0, this._pendingResolve = void 0;
			let { props: n, styles: r } = e, i;
			if (n && !p(n)) for (let e in n) {
				let t = n[e];
				(t === Number || t && t.type === Number) && (e in this._props && (this._props[e] = ue(this._props[e])), (i ||= /* @__PURE__ */ Object.create(null))[O(e)] = !0);
			}
			this._numberProps = i, this._resolveProps(e), this.shadowRoot && this._applyStyles(r), this._connected && this._mount(e);
		}, t = this._def.__asyncLoader;
		if (t) return this._pendingResolve = t().then((t) => {
			t.configureApp = this._def.configureApp, e(this._def = t, !0);
		}), this._pendingResolve;
		e(this._def);
	}
	_mount(e) {
		this._app = this._createApp(e), this._inheritParentContext(), e.configureApp && e.configureApp(this._app), this._app._ceVNode = this._createVNode(), this._app.mount(this._root);
		let t = this._instance && this._instance.exposed;
		if (t) for (let e in t) f(this, e) || Object.defineProperty(this, e, { get: () => F(t[e]) });
	}
	_resolveProps(e) {
		let { props: t } = e, n = p(t) ? t : Object.keys(t || {});
		for (let e of Object.keys(this)) e[0] !== "_" && n.includes(e) && this._setProp(e, this[e]);
		for (let e of n.map(O)) Object.defineProperty(this, e, {
			get() {
				return this._getProp(e);
			},
			set(t) {
				this._setProp(e, t, !0, !this._patching);
			}
		});
	}
	_setAttr(e) {
		if (e.startsWith("data-v-")) return;
		let t = this.hasAttribute(e), n = t ? this.getAttribute(e) : xl, r = O(e);
		t && this._numberProps && this._numberProps[r] && (n = ue(n)), this._setProp(r, n, !1, !0);
	}
	_getProp(e) {
		return this._props[e];
	}
	_setProp(e, t, n = !0, r = !1) {
		if (t !== this._props[e] && (this._dirty = !0, t === xl ? delete this._props[e] : (this._props[e] = t, e === "key" && this._app && (this._app._ceVNode.key = t)), r && this._instance && this._update(), n)) {
			let n = this._ob;
			n && (this._processMutations(n.takeRecords()), n.disconnect()), t === !0 ? this.setAttribute(k(e), "") : typeof t == "string" || typeof t == "number" ? this.setAttribute(k(e), t + "") : t || this.removeAttribute(k(e)), n && n.observe(this, { attributes: !0 });
		}
	}
	_update() {
		let e = this._createVNode();
		this._app && (e.appContext = this._app._context), yu(e, this._root);
	}
	_createVNode() {
		let e = {};
		this.shadowRoot || (e.onVnodeMounted = e.onVnodeUpdated = this._renderSlots.bind(this));
		let t = K(this._def, l(e, this._props));
		return this._instance || (t.ce = (e) => {
			this._instance = e, e.ce = this, e.isCE = !0;
			let t = (e, t) => {
				this.dispatchEvent(new CustomEvent(e, E(t[0]) ? l({ detail: t }, t[0]) : { detail: t }));
			};
			e.emit = (e, ...n) => {
				t(e, n), k(e) !== e && t(k(e), n);
			}, this._setParent();
		}), t;
	}
	_applyStyles(e, t, n) {
		if (!e) return;
		if (t) {
			if (t === this._def || this._styleChildren.has(t)) return;
			this._styleChildren.add(t);
		}
		let r = this._nonce, i = this.shadowRoot, a = n ? this._getStyleAnchor(n) || this._getStyleAnchor(this._def) : this._getRootStyleInsertionAnchor(i), o = null;
		for (let s = e.length - 1; s >= 0; s--) {
			let c = document.createElement("style");
			r && c.setAttribute("nonce", r), c.textContent = e[s], i.insertBefore(c, o || a), o = c, s === 0 && (n || this._styleAnchors.set(this._def, c), t && this._styleAnchors.set(t, c));
		}
	}
	_getStyleAnchor(e) {
		if (!e) return null;
		let t = this._styleAnchors.get(e);
		return t && t.parentNode === this.shadowRoot ? t : (t && this._styleAnchors.delete(e), null);
	}
	_getRootStyleInsertionAnchor(e) {
		for (let t = 0; t < e.childNodes.length; t++) {
			let n = e.childNodes[t];
			if (!(n instanceof HTMLStyleElement)) return n;
		}
		return null;
	}
	_parseSlots() {
		let e = this._slots = {}, t;
		for (; t = this.firstChild;) {
			let n = t.nodeType === 1 && t.getAttribute("slot") || "default";
			(e[n] || (e[n] = [])).push(t), this.removeChild(t);
		}
	}
	_renderSlots() {
		let e = this._getSlots(), t = this._instance.type.__scopeId;
		for (let n = 0; n < e.length; n++) {
			let r = e[n], i = r.getAttribute("name") || "default", a = this._slots[i], o = r.parentNode;
			if (a) for (let e of a) {
				if (t && e.nodeType === 1) {
					let n = t + "-s", r = document.createTreeWalker(e, 1);
					e.setAttribute(n, "");
					let i;
					for (; i = r.nextNode();) i.setAttribute(n, "");
				}
				o.insertBefore(e, r);
			}
			else for (; r.firstChild;) o.insertBefore(r.firstChild, r);
			o.removeChild(r);
		}
	}
	_getSlots() {
		let e = [this];
		this._teleportTargets && e.push(...this._teleportTargets);
		let t = /* @__PURE__ */ new Set();
		for (let n of e) {
			let e = n.querySelectorAll("slot");
			for (let n = 0; n < e.length; n++) t.add(e[n]);
		}
		return Array.from(t);
	}
	_injectChildStyle(e, t) {
		this._applyStyles(e.styles, e, t);
	}
	_beginPatch() {
		this._patching = !0, this._dirty = !1;
	}
	_endPatch() {
		this._patching = !1, this._dirty && this._instance && this._update();
	}
	_hasShadowRoot() {
		return this._def.shadowRoot !== !1;
	}
	_removeChildStyle(e) {}
};
function El(e) {
	let t = Fs();
	return t && t.ce || null;
}
function Dl() {
	let e = El();
	return e && e.shadowRoot;
}
function Ol(e = "$style") {
	{
		let t = Fs();
		if (!t) return r;
		let n = t.type.__cssModules;
		return n && n[e] || r;
	}
}
var kl = /* @__PURE__ */ new WeakMap(), Al = /* @__PURE__ */ new WeakMap(), jl = /* @__PURE__ */ Symbol("_moveCb"), Ml = /* @__PURE__ */ Symbol("_enterCb"), Nl = /* @__PURE__ */ new WeakMap(), Pl = /* @__PURE__ */ ((e) => (delete e.props.mode, e))({
	name: "TransitionGroup",
	props: /* @__PURE__ */ l({}, Cc, {
		tag: String,
		moveClass: String
	}),
	setup(e, { slots: t }) {
		let n = Fs(), r = Kr(), i, a, o, s, c = () => (s === void 0 && (s = i.length > 0 && Ul(i[0].el, n.vnode.el, Il(e))), s);
		return ea(() => {
			if (Nl.delete(n), !c()) {
				i = [], o = void 0;
				return;
			}
			let t = Il(e);
			i.forEach(Fl);
			let r = o && Hl(o, n.vnode.el);
			o = void 0, i.forEach((e) => Ll(e, r));
			let a = i.filter(Rl);
			Rc(n.vnode.el), a.forEach((e) => {
				let n = e.el, r = n.style;
				Ac(n, t), r.transform = r.webkitTransform = r.transitionDuration = "";
				let i = n[jl] = (e) => {
					e && e.target !== n || (!e || e.propertyName.endsWith("transform")) && (n.removeEventListener("transitionend", i), n[jl] = null, jc(n, t));
				};
				n.addEventListener("transitionend", i);
			}), i = [];
		}), () => {
			let l = /* @__PURE__ */ sn(e), u = Dc(l), d = l.tag || V;
			if (i = [], s = void 0, a) for (let e = 0; e < a.length; e++) {
				let t = a[e];
				t.el && t.el instanceof Element && !t.el[Vc] && (i.push(t), ni(t, $r(t, u, r, n)), kl.set(t, zl(t.el)));
			}
			a = t.default ? ri(t.default()) : [];
			for (let e = 0; e < a.length; e++) {
				let t = a[e];
				t.key != null && ni(t, $r(t, u, r, n));
			}
			return i.length && (o = Bl(n), Nl.set(n, c)), K(d, null, a);
		};
	}
});
function Fl(e) {
	let t = e.el;
	t[jl] && t[jl](), t[Ml] && t[Ml]();
}
function Il(e) {
	return e.moveClass || `${e.name || "v"}-move`;
}
function Ll(e, t) {
	Al.set(e, zl(e.el, t));
}
function Rl(e) {
	let t = kl.get(e), n = Al.get(e), r = t.left - n.left, i = t.top - n.top;
	if (r || i) {
		let t = e.el, n = t.style, a = t.getBoundingClientRect(), o = 1, s = 1;
		return t.offsetWidth && (o = a.width / t.offsetWidth), t.offsetHeight && (s = a.height / t.offsetHeight), Number.isFinite(o) && o !== 0 || (o = 1), Number.isFinite(s) && s !== 0 || (s = 1), Math.abs(o - 1) < .01 && (o = 1), Math.abs(s - 1) < .01 && (s = 1), n.transform = n.webkitTransform = `translate(${r / o}px,${i / s}px)`, n.transitionDuration = "0s", e;
	}
}
function zl(e, t) {
	let n = e.getBoundingClientRect();
	return {
		left: n.left - (t ? t.left : 0),
		top: n.top - (t ? t.top : 0)
	};
}
function Bl(e) {
	let t;
	for (let n = e.parent; n; n = n.parent) {
		let r = Nl.get(n);
		if (r) {
			let i = Vl(n.vnode.el, e.vnode.el);
			i && (t ||= []).push(l(zl(i), {
				item: i,
				willMove: r
			}));
		}
	}
	return t;
}
function Vl(e, t) {
	let n = e.nodeType === 1 ? e : e.parentNode;
	for (; t && t.parentNode !== n;) t = t.parentNode;
	if (t && t.nodeType === 1) return t;
}
function Hl(e, t) {
	let n = e.find((e) => e.willMove() && e.item.contains(t));
	return n && zl(n.item, n);
}
function Ul(e, t, n) {
	let r = e.cloneNode(), i = e[xc];
	i && i.forEach((e) => {
		e.split(/\s+/).forEach((e) => e && r.classList.remove(e));
	}), n.split(/\s+/).forEach((e) => e && r.classList.add(e)), r.style.display = "none";
	let a = t.nodeType === 1 ? t : t.parentNode;
	a.appendChild(r);
	let { hasTransform: o } = Fc(r);
	return a.removeChild(r), o;
}
var Wl = (e) => {
	let t = e.props["onUpdate:modelValue"] || !1;
	return p(t) ? (e) => se(t, e) : t;
};
function Gl(e) {
	e.target.composing = !0;
}
function Kl(e) {
	let t = e.target;
	t.composing && (t.composing = !1, t.dispatchEvent(new Event("input")));
}
var ql = /* @__PURE__ */ Symbol("_assign"), Jl = /* @__PURE__ */ Symbol("_initialValue");
function Yl(e, t, n) {
	return t && (e = e.trim()), n && (e = le(e)), e;
}
var Xl = {
	created(e, { modifiers: { lazy: t, trim: n, number: r } }, i) {
		e.parentNode && (e.type === "text" ? e[Jl] = e.defaultValue.replace(/[\r\n]/g, "") : e.type === "textarea" && (e[Jl] = e.defaultValue.replace(/\r\n?/g, "\n"))), e[ql] = Wl(i);
		let a = r || i.props && i.props.type === "number";
		ol(e, t ? "change" : "input", (t) => {
			t.target.composing || e[ql](Yl(e.value, n, a));
		}), (n || a) && ol(e, "change", () => {
			e.value = Yl(e.value, n, a);
		}), t || (ol(e, "compositionstart", Gl), ol(e, "compositionend", Kl), ol(e, "change", Kl));
	},
	mounted(e, { value: t, modifiers: { trim: n, number: r } }) {
		let i = t ?? "", a = e[Jl];
		delete e[Jl], a !== void 0 && (e.type === "text" || e.type === "textarea") && e.value !== a ? e[ql](Yl(e.value, n, r)) : e.value = i;
	},
	beforeUpdate(e, { value: t, oldValue: n, modifiers: { lazy: r, trim: i, number: a } }, o) {
		if (e[ql] = Wl(o), e.composing) return;
		let s = (a || e.type === "number") && !/^0\d/.test(e.value) ? le(e.value) : e.value, c = t ?? "";
		if (s === c) return;
		let l = e.getRootNode();
		(l instanceof Document || l instanceof ShadowRoot) && l.activeElement === e && e.type !== "range" && (r && t === n || i && e.value.trim() === c) || (e.value = c);
	}
}, Zl = {
	deep: !0,
	created(e, t, n) {
		e[ql] = Wl(n), ol(e, "change", () => {
			let t = e._modelValue, n = ru(e), r = e.checked, i = e[ql];
			if (p(t)) {
				let e = Ee(t, n), a = e !== -1;
				if (r && !a) i(t.concat(n));
				else if (!r && a) {
					let n = [...t];
					n.splice(e, 1), i(n);
				}
			} else if (h(t)) {
				let e = new Set(t);
				r ? e.add(n) : e.delete(n), i(e);
			} else i(iu(e, r));
		});
	},
	mounted: Ql,
	beforeUpdate(e, t, n) {
		e[ql] = Wl(n), Ql(e, t, n);
	}
};
function Ql(e, { value: t, oldValue: n }, r) {
	e._modelValue = t;
	let i;
	if (p(t)) i = Ee(t, r.props.value) > -1;
	else if (h(t)) i = t.has(r.props.value);
	else {
		if (t === n) return;
		i = Te(t, iu(e, !0));
	}
	e.checked !== i && (e.checked = i);
}
var $l = {
	created(e, { value: t }, n) {
		e.checked = Te(t, n.props.value), e[ql] = Wl(n), ol(e, "change", () => {
			e[ql](ru(e));
		});
	},
	beforeUpdate(e, { value: t, oldValue: n }, r) {
		e[ql] = Wl(r), t !== n && (e.checked = Te(t, r.props.value));
	}
}, eu = {
	deep: !0,
	created(e, { value: t, modifiers: { number: n } }, r) {
		e._modelValue = t, ol(e, "change", () => {
			let t = Array.prototype.filter.call(e.options, (e) => e.selected).map((e) => n ? le(ru(e)) : ru(e)), r = e.multiple, i = r ? h(e._modelValue) ? new Set(t) : t : t[0], a = e._pendingValue = [r, r ? p(i) ? t.slice() : t : i];
			try {
				e[ql](i);
			} finally {
				Zn(() => {
					e._pendingValue === a && (e._pendingValue = void 0);
				});
			}
		}), e[ql] = Wl(r);
	},
	mounted(e, { value: t }) {
		nu(e, t);
	},
	beforeUpdate(e, { value: t }, n) {
		e._modelValue = t, e[ql] = Wl(n);
	},
	updated(e, { value: t }) {
		let n = e._pendingValue;
		e._pendingValue = void 0, n && n[0] === e.multiple && tu(t, n[1], n[0]) || nu(e, t);
	}
};
function tu(e, t, n) {
	if (!n || p(e)) return Te(e, t);
	if (h(e)) {
		if (e.size !== t.length) return !1;
		for (let n of t) if (!e.has(n)) return !1;
		return !0;
	}
	return !1;
}
function nu(e, t) {
	let n = e.multiple, r = p(t);
	if (!n || r || h(t)) {
		for (let i = 0, a = e.options.length; i < a; i++) {
			let a = e.options[i], o = ru(a);
			if (n) {
				if (r) {
					let e = typeof o;
					a.selected = e === "string" || e === "number" ? t.some((e) => String(e) === String(o)) : Ee(t, o) > -1;
				} else a.selected = t.has(o);
			} else if (Te(ru(a), t)) {
				e.selectedIndex !== i && (e.selectedIndex = i);
				return;
			}
		}
		!n && e.selectedIndex !== -1 && (e.selectedIndex = -1);
	}
}
function ru(e) {
	return "_value" in e ? e._value : e.value;
}
function iu(e, t) {
	let n = t ? "_trueValue" : "_falseValue";
	return n in e ? e[n] : t;
}
var au = {
	created(e, t, n) {
		su(e, t, n, null, "created");
	},
	mounted(e, t, n) {
		su(e, t, n, null, "mounted");
	},
	beforeUpdate(e, t, n, r) {
		su(e, t, n, r, "beforeUpdate");
	},
	updated(e, t, n, r) {
		su(e, t, n, r, "updated");
	}
};
function ou(e, t) {
	switch (e) {
		case "SELECT": return eu;
		case "TEXTAREA": return Xl;
		default: switch (t) {
			case "checkbox": return Zl;
			case "radio": return $l;
			default: return Xl;
		}
	}
}
function su(e, t, n, r, i) {
	let a = ou(e.tagName, n.props && n.props.type)[i];
	a && a(e, t, n, r);
}
function cu() {
	Xl.getSSRProps = ({ value: e }) => ({ value: e }), $l.getSSRProps = ({ value: e }, t) => {
		if (t.props && Te(t.props.value, e)) return { checked: !0 };
	}, Zl.getSSRProps = ({ value: e }, t) => {
		if (p(e)) {
			if (t.props && Ee(e, t.props.value) > -1) return { checked: !0 };
		} else if (h(e)) {
			if (t.props && e.has(t.props.value)) return { checked: !0 };
		} else if (e) return { checked: !0 };
	}, au.getSSRProps = (e, t) => {
		if (typeof t.type != "string") return;
		let n = ou(t.type.toUpperCase(), t.props && t.props.type);
		if (n.getSSRProps) return n.getSSRProps(e, t);
	};
}
var lu = [
	"ctrl",
	"shift",
	"alt",
	"meta"
], uu = {
	stop: (e) => e.stopPropagation(),
	prevent: (e) => e.preventDefault(),
	self: (e) => e.target !== e.currentTarget,
	ctrl: (e) => !e.ctrlKey,
	shift: (e) => !e.shiftKey,
	alt: (e) => !e.altKey,
	meta: (e) => !e.metaKey,
	left: (e) => "button" in e && e.button !== 0,
	middle: (e) => "button" in e && e.button !== 1,
	right: (e) => "button" in e && e.button !== 2,
	exact: (e, t) => lu.some((n) => e[`${n}Key`] && !t.includes(n))
}, du = (e, t) => {
	if (!e) return e;
	let n = e._withMods ||= {}, r = t.join(".");
	return n[r] || (n[r] = ((n, ...r) => {
		for (let e = 0; e < t.length; e++) {
			let r = uu[t[e]];
			if (r && r(n, t)) return;
		}
		return e(n, ...r);
	}));
}, fu = {
	esc: "escape",
	space: " ",
	up: "arrow-up",
	left: "arrow-left",
	right: "arrow-right",
	down: "arrow-down",
	delete: "backspace"
}, pu = (e, t) => {
	let n = e._withKeys ||= {}, r = t.join(".");
	return n[r] || (n[r] = ((n) => {
		if (!("key" in n)) return;
		let r = k(n.key);
		if (t.some((e) => e === r || fu[e] === r)) return e(n);
	}));
}, mu = /* @__PURE__ */ l({ patchProp: vl }, vc), hu, gu = !1;
function _u() {
	return hu ||= Ro(mu);
}
function vu() {
	return hu = gu ? hu : zo(mu), gu = !0, hu;
}
var yu = ((...e) => {
	_u().render(...e);
}), bu = ((...e) => {
	vu().hydrate(...e);
}), xu = ((...e) => {
	let t = _u().createApp(...e), { mount: n } = t;
	return t.mount = (e) => {
		let r = wu(e);
		if (!r) return;
		let i = t._component;
		v(i) || i.render || i.template || (i.template = r.innerHTML), r.nodeType === 1 && (r.textContent = "");
		let a = n(r, !1, Cu(r));
		return r instanceof Element && (r.removeAttribute("v-cloak"), r.setAttribute("data-v-app", "")), a;
	}, t;
}), Su = ((...e) => {
	let t = vu().createApp(...e), { mount: n } = t;
	return t.mount = (e) => {
		let t = wu(e);
		if (t) return n(t, !0, Cu(t));
	}, t;
});
function Cu(e) {
	if (e instanceof SVGElement) return "svg";
	if (typeof MathMLElement == "function" && e instanceof MathMLElement) return "mathml";
}
function wu(e) {
	return y(e) ? document.querySelector(e) : e;
}
var Tu = !1, Eu = () => {
	Tu || (Tu = !0, cu(), Wc());
}, Du = /* @__PURE__ */ t({
	BaseTransition: () => Zr,
	BaseTransitionPropsValidators: () => Jr,
	Comment: () => ls,
	DeprecationTypes: () => null,
	EffectScope: () => Me,
	ErrorCodes: () => Rn,
	ErrorTypeStrings: () => sc,
	Fragment: () => V,
	KeepAlive: () => Vi,
	ReactiveEffect: () => Re,
	Static: () => us,
	Suspense: () => Zo,
	Teleport: () => Vr,
	Text: () => cs,
	TrackOpTypes: () => Tn,
	Transition: () => wc,
	TransitionGroup: () => Pl,
	TriggerOpTypes: () => En,
	VueElement: () => Tl,
	assertNumber: () => Ln,
	callWithAsyncErrorHandling: () => Vn,
	callWithErrorHandling: () => Bn,
	camelize: () => O,
	capitalize: () => ie,
	cloneVNode: () => ws,
	compatUtils: () => null,
	compile: () => Ou,
	computed: () => X,
	createApp: () => xu,
	createBlock: () => W,
	createCommentVNode: () => J,
	createElementBlock: () => U,
	createElementVNode: () => G,
	createHydrationRenderer: () => zo,
	createPropsRestProxy: () => La,
	createRenderer: () => Ro,
	createSSRApp: () => Su,
	createSlots: () => ha,
	createStaticVNode: () => Ts,
	createTextVNode: () => q,
	createVNode: () => K,
	customRef: () => vn,
	defineAsyncComponent: () => Ri,
	defineComponent: () => ai,
	defineCustomElement: () => Sl,
	defineEmits: () => Ta,
	defineExpose: () => Ea,
	defineModel: () => ka,
	defineOptions: () => Da,
	defineProps: () => wa,
	defineSSRCustomElement: () => Cl,
	defineSlots: () => Oa,
	devtools: () => cc,
	effect: () => Ze,
	effectScope: () => Ne,
	getCurrentInstance: () => Fs,
	getCurrentScope: () => Pe,
	getCurrentWatcher: () => An,
	getTransitionRawChildren: () => ri,
	guardReactiveProps: () => Cs,
	h: () => tc,
	handleError: () => Hn,
	hasInjectionContext: () => xr,
	hydrate: () => bu,
	hydrateOnIdle: () => ji,
	hydrateOnInteraction: () => Fi,
	hydrateOnMediaQuery: () => Pi,
	hydrateOnVisible: () => Ni,
	initCustomFormatter: () => nc,
	initDirectivesForSSR: () => Eu,
	inject: () => br,
	isMemoSame: () => ic,
	isProxy: () => on,
	isReactive: () => nn,
	isReadonly: () => rn,
	isRef: () => dn,
	isRuntimeOnly: () => Js,
	isShallow: () => an,
	isVNode: () => _s,
	markRaw: () => cn,
	mergeDefaults: () => Fa,
	mergeModels: () => Ia,
	mergeProps: () => Y,
	nextTick: () => Zn,
	nodeOps: () => vc,
	normalizeClass: () => j,
	normalizeProps: () => ve,
	normalizeStyle: () => A,
	onActivated: () => Ui,
	onBeforeMount: () => Zi,
	onBeforeUnmount: () => ta,
	onBeforeUpdate: () => $i,
	onDeactivated: () => Wi,
	onErrorCaptured: () => oa,
	onMounted: () => Qi,
	onRenderTracked: () => aa,
	onRenderTriggered: () => ia,
	onScopeDispose: () => Fe,
	onServerPrefetch: () => ra,
	onUnmounted: () => na,
	onUpdated: () => ea,
	onWatcherCleanup: () => jn,
	openBlock: () => H,
	patchProp: () => vl,
	popScopeId: () => hr,
	provide: () => yr,
	proxyRefs: () => gn,
	pushScopeId: () => mr,
	queuePostFlushCb: () => tr,
	reactive: () => Zt,
	readonly: () => $t,
	ref: () => N,
	registerRuntimeCompiler: () => qs,
	render: () => yu,
	renderList: () => ma,
	renderSlot: () => ga,
	resolveComponent: () => B,
	resolveDirective: () => da,
	resolveDynamicComponent: () => ua,
	resolveFilter: () => null,
	resolveTransitionHooks: () => $r,
	setBlockTracking: () => hs,
	setDevtoolsHook: () => lc,
	setTransitionHooks: () => ni,
	shallowReactive: () => Qt,
	shallowReadonly: () => en,
	shallowRef: () => P,
	ssrContextKey: () => Sr,
	ssrUtils: () => uc,
	stop: () => Qe,
	toDisplayString: () => M,
	toHandlerKey: () => ae,
	toHandlers: () => va,
	toRaw: () => sn,
	toRef: () => L,
	toRefs: () => yn,
	toValue: () => I,
	transformVNodeArgs: () => ys,
	triggerRef: () => mn,
	unref: () => F,
	useAttrs: () => Ma,
	useCssModule: () => Ol,
	useCssVars: () => Kc,
	useHost: () => El,
	useId: () => oi,
	useModel: () => io,
	useSSRContext: () => Cr,
	useShadowRoot: () => Dl,
	useSlots: () => ja,
	useTemplateRef: () => ci,
	useTransitionState: () => Kr,
	vModelCheckbox: () => Zl,
	vModelDynamic: () => au,
	vModelRadio: () => $l,
	vModelSelect: () => eu,
	vModelText: () => Xl,
	vShow: () => Hc,
	version: () => ac,
	warn: () => oc,
	watch: () => z,
	watchEffect: () => wr,
	watchPostEffect: () => Tr,
	watchSyncEffect: () => Er,
	withAsyncContext: () => Ra,
	withCtx: () => R,
	withDefaults: () => Aa,
	withDirectives: () => _r,
	withKeys: () => pu,
	withMemo: () => rc,
	withModifiers: () => du,
	withScopeId: () => gr
}), Ou = () => {};
// node_modules/vuetify/lib/util/console.js
function ku(e) {
	oc(`Vuetify: ${e}`);
}
function Au(e) {
	oc(`Vuetify error: ${e}`);
}
function ju(e, t) {
	t = Array.isArray(t) ? t.slice(0, -1).map((e) => `'${e}'`).join(", ") + ` or '${t.at(-1)}'` : `'${t}'`, oc(`[Vuetify UPGRADE] '${e}' is deprecated, use ${t} instead.`);
}
// node_modules/@vuetify/v0/dist/constants/globals.mjs
var Mu = typeof window < "u";
Mu && ("ontouchstart" in window || window.navigator.maxTouchPoints);
var Nu = Mu && "matchMedia" in window && typeof window.matchMedia == "function", Pu = Mu && "ResizeObserver" in window, Fu = Mu && "IntersectionObserver" in window;
Mu && "MutationObserver" in window;
// node_modules/@vuetify/v0/dist/utilities/instance.mjs
var Iu = "currentInstance";
function Lu() {
	let e = Du;
	return Iu in e ? e[Iu] : Fs();
}
/* #__NO_SIDE_EFFECTS__ */
function Ru() {
	return !/* @__PURE__ */ Ku(Lu());
}
// node_modules/@vuetify/v0/dist/utilities/helpers.mjs
/* #__NO_SIDE_EFFECTS__ */
function zu(e) {
	return typeof e == "function";
}
/* #__NO_SIDE_EFFECTS__ */
function Bu(e) {
	return typeof e == "string";
}
/* #__NO_SIDE_EFFECTS__ */
function Vu(e) {
	return typeof e == "number";
}
/* #__NO_SIDE_EFFECTS__ */
function Hu(e) {
	return typeof e == "boolean";
}
/* #__NO_SIDE_EFFECTS__ */
function Uu(e) {
	return typeof e == "object" && !!e && !Array.isArray(e);
}
/* #__NO_SIDE_EFFECTS__ */
function Wu(e) {
	return Array.isArray(e);
}
/* #__NO_SIDE_EFFECTS__ */
function Gu(e) {
	return typeof Element < "u" && e instanceof Element;
}
/* #__NO_SIDE_EFFECTS__ */
function Ku(e) {
	return e === null;
}
/* #__NO_SIDE_EFFECTS__ */
function qu(e) {
	return e == null;
}
/* #__NO_SIDE_EFFECTS__ */
function Ju(e) {
	return e === void 0;
}
/* #__NO_SIDE_EFFECTS__ */
function Yu(e) {
	return typeof e == "symbol";
}
/* #__NO_SIDE_EFFECTS__ */
function Xu(e) {
	return /* @__PURE__ */ Vu(e) && Number.isNaN(e);
}
var Zu = /* @__PURE__ */ new Set([
	"__proto__",
	"constructor",
	"prototype"
]);
function Qu(e) {
	if (typeof e != "object" || !e || Array.isArray(e)) return !1;
	let t = Object.getPrototypeOf(e);
	return t === Object.prototype || t === null;
}
/* #__NO_SIDE_EFFECTS__ */
function $u(e, ...t) {
	let n = {};
	for (let t in e) Object.hasOwn(e, t) && (n[t] = e[t]);
	for (let e of t) if (/* @__PURE__ */ Uu(e)) for (let t in e) {
		if (Zu.has(t) || !Object.hasOwn(e, t)) continue;
		let r = e[t];
		if (/* @__PURE__ */ Ju(r)) continue;
		let i = n[t];
		n[t] = Qu(r) && Qu(i) ? /* @__PURE__ */ $u(i, r) : r;
	}
	return n;
}
var ed = 0;
/* #__NO_SIDE_EFFECTS__ */
function td() {
	return /* @__PURE__ */ Ru() ? oi() : `v0-${ed++}`;
}
/* #__NO_SIDE_EFFECTS__ */
function nd(e, t = 0, n = 1) {
	return Number.isFinite(e) ? Math.max(t, Math.min(n, e)) : t;
}
/* #__NO_SIDE_EFFECTS__ */
function rd(e, t = 0) {
	return Array.from({ length: e }, (e, n) => t + n);
}
/* #__NO_SIDE_EFFECTS__ */
function id(e, t = 0) {
	if (!/* @__PURE__ */ Bu(e)) return t;
	let n = Number.parseFloat(e);
	return /* @__PURE__ */ Xu(n) ? t : n;
}
/* #__NO_SIDE_EFFECTS__ */
function ad(e, t) {
	let n = [];
	for (let r of e) {
		let e = t(r);
		/* @__PURE__ */ Ju(e) || n.push(e);
	}
	return n;
}
// node_modules/@vuetify/v0/dist/utilities/diacritics.mjs
var od = /[\u0300-\u036F]/g, sd = /ς/g;
function cd(e) {
	return e.toLowerCase().replace(sd, "σ");
}
var ld = {
	ł: "l",
	ø: "o",
	đ: "d",
	ð: "d",
	þ: "th",
	ħ: "h",
	ŧ: "t",
	ŋ: "n",
	ß: "ss",
	æ: "ae",
	œ: "oe",
	ı: "i",
	Ł: "L",
	Ø: "O",
	Đ: "D",
	Ð: "D",
	Þ: "Th",
	Ħ: "H",
	Ŧ: "T",
	Ŋ: "N",
	ẞ: "Ss",
	Æ: "Ae",
	Œ: "Oe"
}, ud = /* @__PURE__ */ RegExp(`[${Object.keys(ld).join("")}]`, "g");
function dd(e) {
	return e.normalize("NFD").replace(od, "").replace(ud, (e) => ld[e]);
}
function fd(e, t, n) {
	let r = "", i = [], a = 0;
	for (let o of e) {
		let e = t ? cd(o) : o, s = n ? dd(e) : e;
		r += s;
		for (let e = 0; e < s.length; e++) i.push(a);
		a += o.length;
	}
	return i.push(e.length), {
		folded: r,
		map: i
	};
}
function pd(e, t, n) {
	let r = [], i = e.indexOf(t);
	for (; i !== -1 && (r.push([i, i + t.length]), n);) i = e.indexOf(t, i + t.length);
	return r;
}
function md(e, t, n) {
	let r = e[t], i = e[n];
	if (n > 0 && e[n] === e[n - 1]) {
		let t = n, r = e[n];
		for (; t < e.length && e[t] === r;) t++;
		i = e[t];
	}
	return [r, i];
}
function hd(e, t) {
	let n = [];
	for (let [r, i] of e) {
		let e = md(t, r, i), a = n.at(-1);
		a && a[0] === e[0] && a[1] === e[1] || n.push(e);
	}
	return n;
}
function gd(e, t, n, r, i, a) {
	let o = r ? dd(t) : t, s = n ? cd(o) : o;
	if (s.length === 0) return [];
	if (!i) {
		if (!n) return pd(e, s, a);
		let t = cd(e);
		if (t.length === e.length) return pd(t, s, a);
	}
	let { folded: c, map: l } = fd(e, n, i);
	return hd(pd(c, s, a), l);
}
function _d(e, t) {
	let n = [...e, ...t].toSorted((e, t) => e[0] - t[0] || e[1] - t[1]), r = [];
	for (let e of n) {
		let t = r.at(-1);
		t && e[0] < t[1] || r.push(e);
	}
	return r;
}
/* #__NO_SIDE_EFFECTS__ */
function vd(e, t, n = {}) {
	let { ignoreCase: r = !1, ignoreAccents: i = !1, matchAll: a = !1 } = n, o = i === !0 || i === "query", s = i === !0 || i === "target";
	if (o === s) return gd(e, t, r, o, s, a);
	let c = _d(gd(e, t, r, !1, !1, !0), gd(e, t, r, o, s, !0));
	return a ? c : c.slice(0, 1);
}
// node_modules/@vuetify/v0/dist/utilities/errors.mjs
var yd = class extends Error {
	name = "V0Error";
	code;
	key;
	plugin;
	palette;
	seed;
	variant;
	adapter;
	prefix;
	constructor(e, t) {
		let { cause: n, ...r } = t;
		super(e, /* @__PURE__ */ Ju(n) ? void 0 : { cause: n }), this.code = t.code;
		for (let [e, t] of Object.entries(r)) Zu.has(e) || (this[e] = t);
	}
};
// node_modules/@vuetify/v0/dist/composables/createContext/index.mjs
function bd(e, t) {
	let n = br(e, t);
	if (/* @__PURE__ */ Ju(n)) throw new yd(`Context "${String(e)}" not found. Ensure it's provided by an ancestor.`, {
		code: "V0_CONTEXT_MISSING",
		key: e
	});
	return n;
}
function xd(e, t, n) {
	return n ? n.provide(e, t) : yr(e, t), t;
}
function Sd(e, t) {
	if (/* @__PURE__ */ Bu(e) || /* @__PURE__ */ Yu(e)) {
		let n = e;
		function r(e, t) {
			return xd(n, e, t);
		}
		function i() {
			return bd(n, t);
		}
		return [i, r];
	}
	let n = /* @__PURE__ */ Uu(e) ? e.suffix : void 0;
	function r(e, t, r) {
		return xd(n ? `${e}:${n}` : e, t, r);
	}
	function i(e, t) {
		return bd(n ? `${e}:${n}` : e, t);
	}
	return [i, r];
}
// node_modules/@vuetify/v0/dist/composables/createTrinity/index.mjs
function Cd(e, t, n) {
	if (/* @__PURE__ */ Bu(e)) {
		let [n, r] = Sd(e), i = t;
		return [
			n,
			(e = i, t) => r(e, t),
			i
		];
	}
	let r = t, i = n;
	return [
		e,
		(e = i, t) => r(e, t),
		i
	];
}
// node_modules/@vuetify/v0/dist/composables/createPlugin/index.mjs
var wd = Symbol.for("v0:installed-plugins");
function Td(e) {
	let t = e._context;
	return t[wd] ??= /* @__PURE__ */ new Map();
}
function Ed(e, t, n) {
	let r = Td(e).get(t);
	r && (r.context = n);
}
function Dd(e) {
	return { install(t) {
		t.runWithContext(() => {
			let n = Td(t);
			n.has(e.namespace) || (n.set(e.namespace, {
				namespace: e.namespace,
				devtools: e.devtools === !0,
				inspect: e.inspect
			}), e.provide(t), e.setup?.(t), e.devtools);
		});
	} };
}
function Od(e) {
	return e.startsWith("v0:") ? e.slice(3) : e;
}
function kd() {
	return bd("v0:storage");
}
function Ad(e, t, n) {
	function r(n = {}) {
		let { namespace: r = e, persist: i, devtools: a, ...o } = n;
		return Cd(r, t(o));
	}
	function i(t = {}) {
		let { namespace: i = e, persist: a, devtools: o, ...s } = t, c = o ?? n?.devtools ?? !1, l = n?.inspect, u;
		return Dd({
			namespace: i,
			devtools: c,
			inspect: l ? (e) => l(e) : void 0,
			provide: (e) => {
				let [, t, o] = r({
					...s,
					namespace: i
				});
				if (u = o, t(u, e), Ed(e, i, u), a && n?.restore) {
					let e = kd(), t = Od(i), r = e.get(t);
					/* @__PURE__ */ qu(r.value) || n.restore(u, r.value);
				}
			},
			setup: n?.setup || a ? (e) => {
				let t = u;
				if (n?.setup?.(t, e, s), a && n?.persist) {
					let r = kd(), a = Od(i), o = r.get(a), s = z(() => n.persist(t), (e) => {
						o.value = e;
					});
					e.onUnmount(s);
				}
			} : void 0
		});
	}
	function a(t = e) {
		if (n?.fallback) {
			if (!xr()) return n.fallback(t);
			let e = br(t, void 0);
			return /* @__PURE__ */ Ju(e) ? n.fallback(t) : e;
		}
		return bd(t);
	}
	return [
		r,
		i,
		a
	];
}
// node_modules/@vuetify/v0/dist/composables/useLogger/adapters/adapter.mjs
var jd = class {}, Md = class extends jd {
	prefix;
	colors;
	timestamps;
	constructor(e = {}) {
		super(), this.prefix = e.prefix || "v0", this.colors = e.colors !== !1, this.timestamps = e.timestamps !== !1;
	}
	debug(e, ...t) {
		this.log("debug", "debug", e, ...t);
	}
	info(e, ...t) {
		this.log("info", "info", e, ...t);
	}
	warn(e, ...t) {
		this.log("warn", "warn", e, ...t);
	}
	error(e, ...t) {
		this.log("error", "error", e, ...t);
	}
	trace(e, ...t) {
		this.log("trace", "trace", e, ...t);
	}
	fatal(e, ...t) {
		this.log("fatal", "error", e, ...t);
	}
	format(e, t, ...n) {
		return [[
			this.timestamps ? this.timestamp() : "",
			`[${this.prefix} ${e.toLowerCase()}]`,
			t
		].filter(Boolean).join(" "), ...n];
	}
	timestamp() {
		/* v8 ignore next -- defensive fallback, toTimeString always returns valid format */
		return Mu ? (/* @__PURE__ */ new Date()).toTimeString().split(" ")[0] ?? "" : (/* @__PURE__ */ new Date()).toISOString();
	}
	style(e) {
		/* v8 ignore next -- LogLevel union is exhaustive */
		return !this.colors || !Mu ? "" : {
			trace: "color: #64748b",
			debug: "color: #3b82f6",
			info: "color: #10b981",
			warn: "color: #f59e0b",
			error: "color: #ef4444",
			fatal: "color: #dc2626; font-weight: bold",
			silent: ""
		}[e] || "";
	}
	log(e, t, n, ...r) {
		let [i, ...a] = this.format(e, n, ...r), o = this.style(e);
		Mu && o && /* @__PURE__ */ zu(console[t]) ? console[t](`%c${i}`, o, ...a) : /* @__PURE__ */ zu(console[t]) && console[t](i, ...a);
	}
};
// node_modules/@vuetify/v0/dist/composables/useLogger/index.mjs
function Nd(e = {}) {
	let { adapter: t = new Md({ prefix: e.prefix }), level: n = "info", enabled: r = !1 } = e, i = n, a = r;
	function o(e) {
		return {
			trace: 0,
			debug: 1,
			info: 2,
			warn: 3,
			error: 4,
			fatal: 5,
			silent: 6
		}[e] ?? 2;
	}
	function s(e) {
		return a ? o(e) >= o(i) : !1;
	}
	function c(e) {
		return e;
	}
	function l(e, ...n) {
		s("debug") && t.debug(c(e), ...n);
	}
	function u(e, ...n) {
		s("info") && t.info(c(e), ...n);
	}
	function d(e, ...n) {
		s("warn") && t.warn(c(e), ...n);
	}
	function f(e, ...n) {
		s("error") && t.error(c(e), ...n);
	}
	function p(e, ...n) {
		s("trace") && t.trace?.(c(e), ...n);
	}
	function m(e, ...n) {
		s("fatal") && t.fatal?.(c(e), ...n);
	}
	function h(e) {
		i = e;
	}
	function g() {
		return i;
	}
	function _() {
		return a;
	}
	function v() {
		a = !0;
	}
	function y() {
		a = !1;
	}
	return {
		debug: l,
		info: u,
		warn: d,
		error: f,
		trace: p,
		fatal: m,
		level: h,
		current: g,
		enabled: _,
		enable: v,
		disable: y,
		adapter: t
	};
}
var Pd = "v0:logger";
function Fd(e = Pd) {
	function t(t, n) {
		return `[${e} ${n}] ${t}`;
	}
	return {
		debug: (e, ...n) => console.debug(t(e, "debug"), ...n),
		info: (e, ...n) => console.info(t(e, "info"), ...n),
		warn: (e, ...n) => console.warn(t(e, "warn"), ...n),
		error: (e, ...n) => console.error(t(e, "error"), ...n),
		trace: (e, ...n) => console.trace(t(e, "trace"), ...n),
		fatal: (e, ...n) => console.error(t(e, "fatal"), ...n),
		level: () => {},
		current: () => "info",
		enabled: () => !0,
		enable: () => {},
		disable: () => {},
		adapter: new Md({ prefix: e })
	};
}
var [Id, Ld, Rd] = /* @__PURE__ */ Ad(Pd, (e) => Nd(e), {
	fallback: (e) => Fd(e),
	inspect: (e) => ({
		level: e.current(),
		enabled: e.enabled(),
		adapter: e.adapter.constructor.name
	}),
	setup: (e, t, n) => {}
});
function zd(e, t) {
	let n = `[${t}]`;
	function r(e) {
		return (t, ...r) => e(`${n} ${t}`, ...r);
	}
	return {
		...e,
		debug: r(e.debug),
		info: r(e.info),
		warn: r(e.warn),
		error: r(e.error),
		trace: r(e.trace),
		fatal: r(e.fatal)
	};
}
function Bd(e) {
	let t = Rd();
	return /* @__PURE__ */ Ju(e) || !e.trim() ? t : zd(t, e);
}
// node_modules/@vuetify/v0/dist/composables/createRegistry/index.mjs
function Vd(e) {
	let t = Bd(), n = e?.events ?? !1, r = e?.reactive ?? !1, i = r ? /* @__PURE__ */ Qt(/* @__PURE__ */ new Map()) : /* @__PURE__ */ new Map(), a = /* @__PURE__ */ new Map(), o = /* @__PURE__ */ new Map(), s = /* @__PURE__ */ new Map(), c = /* @__PURE__ */ new Map(), l = /* @__PURE__ */ new WeakSet(), u = [], d = /* @__PURE__ */ P(0), f = 0, p = !1, m = Infinity, h = -Infinity, g = !1, _ = !1, v = [];
	function y(e, t) {
		let n = c.get(e);
		if (n) for (let e of n) e(t);
	}
	function b(e, t = void 0) {
		n && (g ? v.push({
			event: e,
			data: t
		}) : y(e, t));
	}
	function x(e, r) {
		n ? (c.has(e) || c.set(e, /* @__PURE__ */ new Set()), c.get(e).add(r)) : t.warn("Events are disabled. Initialize with `createRegistry({ events: true })` to enable.");
	}
	function S(e, r) {
		n ? c.get(e)?.delete(r) : t.warn("Events are disabled. Initialize with `createRegistry({ events: true })` to enable.");
	}
	function C() {
		c.clear(), ie();
	}
	function w(e) {
		return i.get(e);
	}
	function T(e, t = {}, n) {
		p && se();
		let r = w(e);
		if (!r) return ce({
			...t,
			id: e
		});
		let a = Object.hasOwn(t, "value"), o = r.value, c = r.valueIsIndex;
		return a && (/* @__PURE__ */ Ju(t.value) ? (o = r.index, c = !0) : (o = t.value, c = !1), c !== r.valueIsIndex && (c ? f++ : f--), Object.is(o, r.value) || (ne(r.value, e), te(o, e))), Object.assign(r, t, {
			id: e,
			index: r.index,
			value: o,
			valueIsIndex: c
		}), i.set(e, r), s.clear(), b("update:ticket", r), n && b(n, r), r;
	}
	function E(e) {
		p && se();
		let t = a.get(e);
		return t ? t.slice() : void 0;
	}
	function D(e) {
		return p && se(), o.get(e);
	}
	function ee(e) {
		return i.has(e);
	}
	function te(e, t) {
		let n = a.get(e);
		n ? n.includes(t) || n.push(t) : a.set(e, [t]);
	}
	function ne(e, t) {
		let n = a.get(e);
		if (!n) return;
		let r = n.filter((e) => e !== t);
		r.length === 0 ? a.delete(e) : a.set(e, r);
	}
	function O() {
		r && d.value;
		let e = s.get("keys");
		if (!/* @__PURE__ */ Ju(e)) return e;
		let t = u.map((e) => e.id);
		return s.set("keys", t), t;
	}
	function re() {
		r && d.value;
		let e = s.get("values");
		if (!/* @__PURE__ */ Ju(e)) return e;
		let t = u.slice();
		return s.set("values", t), t;
	}
	function k() {
		r && d.value;
		let e = s.get("entries");
		if (!/* @__PURE__ */ Ju(e)) return e;
		let t = u.map((e) => [e.id, e]);
		return s.set("entries", t), t;
	}
	function ie() {
		u.length = 0, i.clear(), a.clear(), o.clear(), ae(), f = 0, p = !1, m = Infinity, h = -Infinity, b("clear:registry");
	}
	function ae() {
		s.clear(), g ? _ = !0 : d.value++;
	}
	function oe(e) {
		if (g) return e();
		g = !0, _ = !1, v = [];
		try {
			return e();
		} finally {
			g = !1;
			let e = v;
			v = [], s.clear();
			try {
				for (let { event: t, data: n } of e) y(t, n);
			} finally {
				_ && d.value++;
			}
		}
	}
	function se() {
		let e = u.length, t = m === Infinity ? 0 : m, n = h === -Infinity ? e - 1 : Math.min(h, e - 1), r = t === 0 && n === e - 1;
		if (ae(), r) a.clear(), o.clear();
		else for (let e = t; e <= n; e++) {
			let t = u[e];
			o.delete(t.index), t.valueIsIndex && ne(t.value, t.id);
		}
		for (let e = t; e <= n; e++) {
			let t = u[e];
			t.valueIsIndex ? (t.value = e, te(t.value, t.id)) : r && te(t.value, t.id), t.index = e, o.set(e, t.id);
		}
		p = !1, m = Infinity, h = -Infinity, b("reindex:registry");
	}
	function ce(e = {}) {
		p && se();
		let n = i.size, a = /* @__PURE__ */ qu(e.id), s = e.id ?? /* @__PURE__ */ td();
		if (ee(s)) return t.warn(`Ticket "${s}" already exists. Use \`upsert()\` to update or check \`has()\` before registering.`), w(s);
		let c = /* @__PURE__ */ Ju(e.value), d = n, m = c ? d : e.value, h = e.valueIsIndex ?? c;
		h && f++;
		let g = {
			unregister: () => le(s),
			...e,
			id: s,
			index: d,
			value: m,
			valueIsIndex: h
		}, _ = r ? /* @__PURE__ */ Qt(g) : g;
		return a && l.add(_), i.set(_.id, _), u.push(_), o.set(_.index, _.id), te(_.value, _.id), ae(), b("register:ticket", _), _;
	}
	function le(e) {
		let t = i.get(e);
		if (!t) return;
		t.valueIsIndex && f--;
		let n = t.index;
		u[n] !== t && (n = u.indexOf(t)), n !== -1 && u.splice(n, 1), i.delete(t.id), o.delete(t.index), ne(t.value, t.id);
		let r = f > 0 && t.index < i.size;
		r || ae(), m = Math.min(m, t.index), r ? se() : p = !0, b("unregister:ticket", t);
	}
	function ue(e) {
		return oe(() => e.map((e) => ce(e)));
	}
	function de(e) {
		let t = { ...e };
		return delete t.index, delete t.valueIsIndex, delete t.unregister, l.has(e) && delete t.id, e.valueIsIndex && delete t.value, t;
	}
	function fe(e) {
		let t = [], n = /* @__PURE__ */ new Set();
		for (let r of e) {
			if (n.has(r)) continue;
			let e = i.get(r);
			e && (t.push(e), n.add(r));
		}
		return t.length === 0 ? [] : (oe(() => {
			let e = 0;
			for (let t of u) n.has(t.id) || (u[e++] = t);
			u.length = e, ae();
			for (let e of t) e.valueIsIndex && f--, m = Math.min(m, e.index), i.delete(e.id), o.delete(e.index), ne(e.value, e.id);
			for (let e of t) b("unregister:ticket", e);
			f > 0 && m < i.size ? se() : p = !0;
		}), t.map((e) => de(e)));
	}
	function pe(e, t) {
		p && se();
		let n = i.get(e);
		if (!n) return;
		let r = i.size, a = /* @__PURE__ */ nd(t, 0, r - 1), o = n.index;
		return o === a ? n : oe(() => (u.splice(o, 1), u.splice(a, 0, n), m = Math.min(o, a), h = Math.max(o, a), se(), b("update:ticket", n), n));
	}
	function A(e) {
		if (p && se(), e.length !== i.size) return;
		let t = /* @__PURE__ */ new Set(), n = [];
		for (let r of e) {
			if (t.has(r)) return;
			let e = i.get(r);
			if (!e) return;
			t.add(r), n.push(e);
		}
		oe(() => {
			for (let [e, t] of n.entries()) u[e] = t;
			m = 0, h = -Infinity, se();
		});
	}
	function me(e = "first", t, n) {
		if (i.size === 0) return;
		p && se();
		let r = u.length;
		if (!n && /* @__PURE__ */ Ju(t)) return e === "first" ? u[0] : u.at(-1);
		let a = /* @__PURE__ */ Ju(t) ? void 0 : /* @__PURE__ */ nd(t, 0, r - 1);
		if (e === "last") {
			let e = /* @__PURE__ */ Ju(a) ? r - 1 : a;
			for (let t = e; t >= 0; t--) {
				let e = u[t];
				if (!n || n(e)) return e;
			}
		} else {
			let e = /* @__PURE__ */ Ju(a) ? 0 : a;
			for (let t = e; t < r; t++) {
				let e = u[t];
				if (!n || n(e)) return e;
			}
		}
	}
	return {
		collection: i,
		emit: b,
		on: x,
		off: S,
		dispose: C,
		has: ee,
		keys: O,
		clear: ie,
		browse: E,
		entries: k,
		values: re,
		lookup: D,
		get: w,
		upsert: T,
		register: ce,
		unregister: le,
		reindex: se,
		move: pe,
		reorder: A,
		seek: me,
		batch: oe,
		onboard: ue,
		offboard: fe,
		get size() {
			return i.size;
		}
	};
}
// node_modules/@vuetify/v0/dist/composables/createModel/index.mjs
function Hd(e = {}) {
	let { disabled: t = !1, enroll: n = !0, multiple: r = !1, ...i } = e, a = Vd(i), o = /* @__PURE__ */ Qt(/* @__PURE__ */ new Set()), s = X(() => new Set(/* @__PURE__ */ ad(o, a.get))), c = X(() => {
		let e = /* @__PURE__ */ new Set();
		for (let t of s.value) e.add(I(t.value));
		return e;
	});
	function l(e) {
		if (I(t)) return;
		let n = a.get(e);
		n && !I(n.disabled) && (I(r) || o.clear(), o.add(e));
	}
	function u(e) {
		if (I(t)) return;
		let n = a.get(e);
		n && !I(n.disabled) && o.delete(e);
	}
	function d(e) {
		I(t) || (f(e) ? u(e) : l(e));
	}
	function f(e) {
		return o.has(e);
	}
	function p(e, t) {
		let n = e[0], i = !1;
		for (let e of o) {
			let t = a.get(e);
			t && /* @__PURE__ */ dn(t.value) && (/* @__PURE__ */ Ju(n) || (t.value.value = n), i = !0);
		}
		if (i || (I(r) || o.clear(), /* @__PURE__ */ Ju(n))) return;
		let s = a.browse(/* @__PURE__ */ sn(n))?.values().next().value;
		/* @__PURE__ */ Ju(s) || l(s);
	}
	function m(e = {}) {
		let r = e.id ?? /* @__PURE__ */ td(), i = {
			disabled: !1,
			unregister: () => h(r),
			...e,
			isSelected: /* @__PURE__ */ L(() => f(r)),
			id: r
		}, o = a.register(i);
		return I(n) && !I(t) && !I(o.disabled) && l(r), o;
	}
	function h(e) {
		o.delete(e), a.unregister(e);
	}
	function g(e) {
		return a.batch(() => e.map((e) => m(e)));
	}
	function _(e) {
		for (let t of e) o.delete(t);
		return a.offboard(e);
	}
	function v() {
		o.clear();
	}
	function y() {
		v(), a.clear();
	}
	function b() {
		v(), a.dispose();
	}
	return {
		...a,
		disabled: t,
		selectedIds: o,
		selectedItems: s,
		selectedValues: c,
		register: m,
		onboard: g,
		unregister: h,
		offboard: _,
		clear: y,
		dispose: b,
		reset: v,
		select: l,
		unselect: u,
		toggle: d,
		selected: f,
		apply: p,
		get size() {
			return a.size;
		}
	};
}
// node_modules/@vuetify/v0/dist/composables/createSelection/index.mjs
function Ud(e = {}) {
	let { enroll: t = !1, mandatory: n = !1, multiple: r = !1, ...i } = e, a = Hd({
		...i,
		multiple: r,
		enroll: !1
	});
	function o(e = "first", t) {
		return a.seek(e, t, (e) => !I(e.disabled));
	}
	function s() {
		if (!I(n) || a.size === 0 || a.selectedIds.size > 0) return;
		let e = o("first");
		e && a.select(e.id);
	}
	function c(e) {
		I(a.disabled) || I(n) && a.selectedIds.size === 1 || a.selectedIds.delete(e);
	}
	function l(e) {
		if (I(a.disabled)) return;
		let t = a.get(e);
		t && !I(t.disabled) && c(e);
	}
	function u(e) {
		I(a.disabled) || (a.selectedIds.has(e) ? l(e) : a.select(e));
	}
	function d(e, t) {
		let i = t?.multiple ?? I(r), o = new Set(a.selectedIds), s = /* @__PURE__ */ new Set();
		if (i) {
			for (let t of e) {
				let e = a.browse(/* @__PURE__ */ sn(t));
				if (!/* @__PURE__ */ Ju(e)) for (let t of e) {
					let e = a.get(t);
					e && !I(e.disabled) && s.add(t);
				}
			}
			if (I(n) && s.size === 0) return;
			for (let e of o) s.has(e) || a.selectedIds.delete(e);
			for (let e of s) a.selectedIds.add(e);
		} else {
			for (let t of e) {
				let e = a.browse(/* @__PURE__ */ sn(t));
				if (!/* @__PURE__ */ Ju(e)) for (let t of e) s.add(t);
			}
			let t = s.values().next().value, n = o.values().next().value;
			/* @__PURE__ */ Ju(n) || c(n), /* @__PURE__ */ Ju(t) || a.select(t);
		}
	}
	function f(e = {}) {
		let r = e.id ?? /* @__PURE__ */ td(), i = {
			select: () => a.select(r),
			unselect: () => l(r),
			toggle: () => u(r),
			...e,
			id: r
		}, o = a.register(i);
		return I(t) && !I(a.disabled) && !I(o.disabled) && a.select(o.id), I(n) === "force" && s(), o;
	}
	function p(e) {
		let t = a.batch(() => e.map((e) => f(e)));
		return I(n) === "force" && s(), t;
	}
	return {
		...a,
		multiple: r,
		register: f,
		onboard: p,
		unselect: l,
		toggle: u,
		apply: d,
		mandate: s,
		seek: o,
		get size() {
			return a.size;
		}
	};
}
// node_modules/@vuetify/v0/dist/composables/createSingle/index.mjs
function Wd(e = {}) {
	let { mandatory: t = !1, ...n } = e, r = Ud({
		...n,
		mandatory: t,
		multiple: !1
	}), i = /* @__PURE__ */ L(() => r.selectedIds.values().next().value), a = /* @__PURE__ */ L(() => r.selectedItems.value.values().next().value), o = /* @__PURE__ */ L(() => a.value?.index ?? -1), s = /* @__PURE__ */ L(() => a.value?.value);
	return {
		...r,
		selectedId: i,
		selectedItem: a,
		selectedIndex: o,
		selectedValue: s,
		get size() {
			return r.size;
		}
	};
}
// node_modules/@vuetify/v0/dist/composables/createTokens/index.mjs
function Gd(e = {}, t = {}) {
	let n = Bd(), r = Vd({
		...t,
		events: !0
	}), i = /* @__PURE__ */ new Map();
	function a() {
		i.clear();
	}
	r.on("register:ticket", a), r.on("unregister:ticket", a), r.on("update:ticket", a), r.on("reindex:registry", a), r.on("clear:registry", a), r.onboard(/* @__PURE__ */ Kd(e, t.prefix, !!t.flat));
	function o(e) {
		return /* @__PURE__ */ Bu(e) && e.length > 2 && e[0] === "{" && e.at(-1) === "}";
	}
	function s(e) {
		return /* @__PURE__ */ Uu(e) && "$value" in e;
	}
	function c(e, t = /* @__PURE__ */ new Set()) {
		let a = /* @__PURE__ */ Bu(e) ? e : JSON.stringify(e);
		if (i.has(a)) return i.get(a);
		let l = s(e) ? e.$value : e, u = /* @__PURE__ */ Bu(l) && o(l);
		if (s(e) && !u) return i.set(a, l), l;
		let d = u ? l.slice(1, -1) : String(l);
		if (t.has(d)) {
			n.warn(`Circular alias detected for "${d}"`), i.set(a, void 0);
			return;
		}
		t.add(d);
		let f = r.get(d), p = [];
		if (!f && d.includes(".")) {
			let e = d.split(".");
			for (let t = e.length - 1; t > 0; t--) {
				let n = e.slice(0, t).join("."), i = e.slice(t), a = r.get(n);
				if (!/* @__PURE__ */ Ju(a?.value)) {
					f = a, p = i;
					break;
				}
			}
		}
		if (/* @__PURE__ */ Ju(f?.value)) {
			u && n.warn(`Alias not found for "${String(l)}"`), i.set(a, void 0);
			return;
		}
		let m = f.value;
		if (p.length > 0) {
			s(m) && (m = m.$value);
			for (let e of p) {
				if (!/* @__PURE__ */ Uu(m) || Zu.has(e) || !Object.prototype.hasOwnProperty.call(m, e)) {
					m = void 0;
					break;
				}
				m = m[e], s(m) && (m = m.$value);
			}
			if (/* @__PURE__ */ Ju(m)) {
				n.warn(`Path not found inside "${d}": ${p.join(".")}`), i.set(a, void 0);
				return;
			}
		} else s(m) && (m = m.$value);
		let h = /* @__PURE__ */ Bu(m) && o(m) ? c(m, t) : m;
		return i.set(a, h), h;
	}
	return {
		...r,
		resolve: c,
		isAlias: o,
		get size() {
			return r.size;
		}
	};
}
/* #__NO_SIDE_EFFECTS__ */
function Kd(e, t = "", n = !1) {
	let r = [], i = [{
		tokens: e,
		prefix: t,
		flat: n
	}];
	for (; i.length > 0;) {
		let { tokens: e, prefix: t, flat: n } = i.pop(), a = {};
		for (let t in e) Object.hasOwn(e, t) && t.startsWith("$") && (a[t] = e[t]);
		Object.keys(a).length > 0 && t && r.push({
			id: t,
			value: a
		});
		for (let a in e) {
			if (!Object.hasOwn(e, a) || Zu.has(a) || a.startsWith("$")) continue;
			let o = e[a], s = t ? `${t}.${a}` : a;
			if (!/* @__PURE__ */ Uu(o)) r.push({
				id: s,
				value: o
			});
			else if ("$value" in o) {
				r.push({
					id: s,
					value: o
				});
				let e = o.$value;
				if (/* @__PURE__ */ Uu(e) && !n) for (let t in e) {
					if (!Object.hasOwn(e, t) || Zu.has(t) || t.startsWith("$")) continue;
					let a = e[t], o = `${s}.${t}`;
					/* @__PURE__ */ Uu(a) ? "$value" in a ? r.push({
						id: o,
						value: a
					}) : i.push({
						tokens: a,
						prefix: o,
						flat: n
					}) : r.push({
						id: o,
						value: a
					});
				}
			} else n ? r.push({
				id: s,
				value: o
			}) : i.push({
				tokens: o,
				prefix: s,
				flat: n
			});
		}
	}
	return r;
}
// node_modules/@vuetify/v0/dist/composables/useLocale/adapters/adapter.mjs
var qd = class {}, Jd = class extends qd {
	context;
	constructor(e) {
		super(), this.context = e;
	}
	t(e, ...t) {
		let n = this.lookup(e, t);
		return /* @__PURE__ */ Ju(n) ? this.interpolate(e, t) : n;
	}
	ti(e, ...t) {
		return this.lookup(e, t);
	}
	n(e) {
		let t = this.context.selectedId.value;
		return !Mu || !t ? e.toString() : new Intl.NumberFormat(String(t)).format(e);
	}
	lookup(e, t) {
		let n = this.context.selectedId.value;
		if (!n) return;
		let r = this.context.tokens.get(`${n}.${e}`)?.value;
		if (/* @__PURE__ */ Bu(r)) return this.interpolate(this.resolve(n, r), t);
		if (this.context.fallbackLocale) {
			let n = this.context.tokens.get(`${this.context.fallbackLocale}.${e}`)?.value;
			if (/* @__PURE__ */ Bu(n)) return this.interpolate(this.resolve(this.context.fallbackLocale, n), t);
		}
	}
	resolve(e, t, n = /* @__PURE__ */ new Set()) {
		return t.replace(/{([a-zA-Z0-9.\-_]+)}/g, (t, r) => {
			let [i, ...a] = r.split("."), o = this.context.has(i) ? i : e, s = `${o}.${this.context.has(i) ? a.join(".") : r}`;
			if (n.has(s)) return t;
			let c = this.context.tokens.get(s)?.value;
			return /* @__PURE__ */ Bu(c) ? this.resolve(o, c, new Set(n).add(s)) : t;
		});
	}
	interpolate(e, t) {
		let n = e, r = t;
		if (r.length > 0 && /* @__PURE__ */ Uu(r[0])) {
			let e = r[0];
			n = n.replace(/{([a-zA-Z][a-zA-Z0-9_]*)}/g, (t, n) => /* @__PURE__ */ Ju(e[n]) ? t : String(e[n])), r = r.slice(1);
		}
		return n = n.replace(/\{(\d+)\}/g, (e, t) => {
			let n = Number.parseInt(t, 10);
			return /* @__PURE__ */ Ju(r[n]) ? e : String(r[n]);
		}), n;
	}
};
// node_modules/@vuetify/v0/dist/composables/useLocale/index.mjs
function Yd(e = {}) {
	let { adapter: t, messages: n = {}, fallback: r, ...i } = e, a = Gd(n), o = Wd({
		...i,
		reactive: !0
	});
	for (let e in n) o.register({ id: e }), e === i.default && !o.selectedId.value && o.select(e);
	let s = t ?? new Jd({
		tokens: a,
		selectedId: o.selectedId,
		fallbackLocale: r,
		has: (e) => o.has(e)
	});
	function c(e, ...t) {
		return s.t(e, ...t);
	}
	function l(e, ...t) {
		return s.ti(e, ...t);
	}
	function u(e) {
		return s.n(e);
	}
	function d(e = {}) {
		let { messages: t, ...n } = e;
		return t && n.id && !o.has(n.id) && a.onboard(/* @__PURE__ */ Kd({ [n.id]: t })), o.register(n);
	}
	return {
		...o,
		t: c,
		ti: l,
		n: u,
		register: d,
		adapter: s,
		get size() {
			return o.size;
		}
	};
}
// node_modules/@vuetify/v0/dist/composables/toArray/index.mjs
/* #__NO_SIDE_EFFECTS__ */
function Xd(e) {
	return /* @__PURE__ */ qu(e) ? [] : /* @__PURE__ */ Wu(e) ? e : [e];
}
// node_modules/@vuetify/v0/dist/composables/useEventListener/index.mjs
function Zd(e, t, n, r) {
	let i = [];
	function a() {
		for (let e of i) e();
		i.length = 0;
	}
	function o(e, t, n, r) {
		return e.addEventListener(t, n, r), () => e.removeEventListener(t, n, r);
	}
	let s = z(() => [
		I(e),
		I(t),
		F(n),
		I(r)
	], ([e, t, n, r]) => {
		if (a(), !e) return;
		let s = /* @__PURE__ */ Xd(t), c = /* @__PURE__ */ Xd(n);
		for (let t of s) for (let n of c) i.push(o(e, t, n, r));
	}, {
		immediate: !0,
		flush: "post"
	});
	function c() {
		s(), a();
	}
	return Fe(c, !0), c;
}
function Qd(e, t, n) {
	return Mu ? Zd(window, e, t, n) : () => {};
}
// node_modules/@vuetify/v0/dist/composables/toElement/index.mjs
/* #__NO_SIDE_EFFECTS__ */
function $d(e) {
	if (!e) return;
	if (/* @__PURE__ */ Gu(e)) return e;
	let t = /* @__PURE__ */ zu(e) ? e() : /* @__PURE__ */ Uu(e) && "value" in e ? e.value : e;
	if (t) {
		if (/* @__PURE__ */ Gu(t)) return t;
		if (/* @__PURE__ */ Uu(t) && "$el" in t) return t.$el;
	}
}
// node_modules/@vuetify/v0/dist/composables/useHydration/index.mjs
function ef() {
	let e = /* @__PURE__ */ P(!1), t = /* @__PURE__ */ P(!1);
	function n() {
		e.value = !0;
	}
	function r() {
		t.value = !0;
	}
	return {
		isHydrated: /* @__PURE__ */ en(e),
		isSettled: /* @__PURE__ */ en(t),
		hydrate: n,
		settle: r
	};
}
function tf() {
	return {
		isHydrated: /* @__PURE__ */ en(/* @__PURE__ */ P(!0)),
		isSettled: /* @__PURE__ */ en(/* @__PURE__ */ P(!0)),
		hydrate: () => {},
		settle: () => {}
	};
}
var [nf, rf, af] = /* @__PURE__ */ Ad("v0:hydration", () => ef(), {
	fallback: () => tf(),
	setup: (e, t) => {
		let { mount: n } = t;
		t.mount = (...r) => {
			let i = n(...r);
			return Zn().then(() => {
				e.hydrate(), Zn().then(() => e.settle());
			}), t.mount = n, i;
		};
	}
});
// node_modules/@vuetify/v0/dist/composables/createObserver/index.mjs
function of(e, t, n) {
	let { isHydrated: r } = af(), i = /* @__PURE__ */ L(() => /* @__PURE__ */ $d(e)), a = /* @__PURE__ */ P(void 0), o = /* @__PURE__ */ P(!1), s = /* @__PURE__ */ L(() => !!a.value && !o.value);
	function c(e) {
		n.onEntry?.(e), t(e), n.once && (!n.shouldStop || n.shouldStop(e)) && m();
	}
	function l() {
		if (/* @__PURE__ */ Ku(a.value)) return;
		let e = i.value;
		if (r.value && n.supports && /* @__PURE__ */ Gu(e) && !o.value && (a.value = n.create(c), n.observe(a.value, e), n.immediate)) {
			let r = n.immediate(e);
			n.onceIncludesImmediate ? c(r) : (n.onEntry?.(r), t(r));
		}
	}
	z(i, (e, t) => {
		(t || a.value) && d(), r.value && /* @__PURE__ */ Gu(e) && l();
	}, { immediate: !0 });
	let u;
	r.value || (u = z(() => r.value, (e) => {
		e && /* @__PURE__ */ Gu(i.value) && !a.value && (l(), u?.(), u = void 0);
	}));
	function d() {
		a.value &&= (a.value.disconnect(), void 0);
	}
	function f() {
		o.value = !0, n.onPause?.(), a.value?.disconnect();
	}
	function p() {
		o.value = !1, l();
	}
	function m() {
		u?.(), u = void 0, d(), a.value = null;
	}
	return Fe(m, !0), {
		isActive: /* @__PURE__ */ en(s),
		isPaused: /* @__PURE__ */ en(o),
		pause: f,
		resume: p,
		stop: m
	};
}
// node_modules/@vuetify/v0/dist/composables/useResizeObserver/index.mjs
/* #__NO_SIDE_EFFECTS__ */
function sf(e) {
	let t = e.getBoundingClientRect(), n = getComputedStyle(e), r = {
		top: /* @__PURE__ */ id(n.paddingTop),
		left: /* @__PURE__ */ id(n.paddingLeft),
		right: /* @__PURE__ */ id(n.paddingRight),
		bottom: /* @__PURE__ */ id(n.paddingBottom)
	}, i = r.left + r.right, a = r.top + r.bottom, o = /* @__PURE__ */ id(n.borderLeftWidth) + /* @__PURE__ */ id(n.borderRightWidth), s = /* @__PURE__ */ id(n.borderTopWidth) + /* @__PURE__ */ id(n.borderBottomWidth), c = n.boxSizing === "border-box", l = /* @__PURE__ */ id(n.width, t.width), u = /* @__PURE__ */ id(n.height, t.height), d = {
		border: c ? l : l + i + o,
		content: Math.max(0, c ? l - i - o : l)
	}, f = {
		border: c ? u : u + a + s,
		content: Math.max(0, c ? u - a - s : u)
	}, p = /* @__PURE__ */ Bu(n.writingMode) && n.writingMode.startsWith("vertical"), m = p ? f : d, h = p ? d : f;
	return {
		contentRect: {
			width: d.content,
			height: f.content,
			top: r.top,
			left: r.left
		},
		borderBoxSize: [{
			inlineSize: m.border,
			blockSize: h.border
		}],
		contentBoxSize: [{
			inlineSize: m.content,
			blockSize: h.content
		}],
		target: e
	};
}
function cf(e, t, n = {}) {
	return of(e, t, {
		supports: Pu,
		once: n.once,
		create: (e) => new ResizeObserver((t) => {
			e(t.map((e) => {
				let t = e.borderBoxSize && e.contentBoxSize ? e : /* @__PURE__ */ sf(e.target);
				return {
					contentRect: {
						width: e.contentRect.width,
						height: e.contentRect.height,
						top: e.contentRect.top,
						left: e.contentRect.left
					},
					borderBoxSize: t.borderBoxSize,
					contentBoxSize: t.contentBoxSize,
					target: e.target
				};
			}));
		}),
		observe: (e, t) => e.observe(t, { box: n.box ?? "content-box" }),
		immediate: n.immediate ? (e) => [/* @__PURE__ */ sf(e)] : void 0
	});
}
function lf(e) {
	let t = /* @__PURE__ */ P(0), n = /* @__PURE__ */ P(0), { pause: r, resume: i, stop: a, isActive: o, isPaused: s } = cf(e, (e) => {
		let r = e[0];
		/* v8 ignore next 4 -- defensive: ResizeObserver always passes an entry array with at least one entry */
		r && (t.value = r.contentRect.width, n.value = r.contentRect.height);
	}, { immediate: !0 });
	function c() {
		t.value = 0, n.value = 0, r();
	}
	return {
		width: /* @__PURE__ */ en(t),
		height: /* @__PURE__ */ en(n),
		isActive: /* @__PURE__ */ en(o),
		isPaused: /* @__PURE__ */ en(s),
		pause: c,
		resume: i,
		stop: a
	};
}
// node_modules/@vuetify/v0/dist/composables/useTimer/index.mjs
function uf(e, t = {}) {
	let { duration: n = 1e3, repeat: r = !1 } = t;
	function i() {
		return I(n);
	}
	let a = /* @__PURE__ */ P(i()), o = /* @__PURE__ */ P(!1), s = /* @__PURE__ */ P(!1), c, l, u = 0, d = a.value;
	function f() {
		/* @__PURE__ */ Ju(c) || (globalThis.clearTimeout(c), c = void 0);
	}
	function p() {
		m(), Mu && (l = globalThis.setInterval(() => {
			if (!o.value || s.value) return;
			let e = Date.now() - u;
			a.value = Math.max(0, d - e);
		}, 100));
	}
	function m() {
		/* @__PURE__ */ Ju(l) || (globalThis.clearInterval(l), l = void 0);
	}
	function h() {
		f(), m(), e(), r ? g(i()) : (o.value = !1, a.value = 0);
	}
	function g(e) {
		f(), m(), d = e, u = Date.now(), a.value = e, o.value = !0, s.value = !1, c = globalThis.setTimeout(h, e), p();
	}
	function _() {
		let e = i();
		e < 0 || g(e);
	}
	function v() {
		f(), m(), o.value = !1, s.value = !1, a.value = i();
	}
	function y() {
		if (!o.value || s.value) return;
		let e = Date.now() - u;
		d = Math.max(0, d - e), a.value = d, f(), m(), s.value = !0;
	}
	function b() {
		s.value && (s.value = !1, u = Date.now(), c = globalThis.setTimeout(h, d), p());
	}
	return Fe(() => {
		f(), m();
	}, !0), {
		start: _,
		stop: v,
		pause: y,
		resume: b,
		remaining: a,
		isActive: o,
		isPaused: s
	};
}
// node_modules/@vuetify/v0/dist/composables/useIntersectionObserver/index.mjs
function df(e, t, n = {}) {
	let r = /* @__PURE__ */ P(!1);
	return {
		...of(e, t, {
			supports: Fu,
			once: n.once,
			create: (e) => new IntersectionObserver((t) => {
				e(t.map((e) => ({
					boundingClientRect: e.boundingClientRect,
					intersectionRatio: e.intersectionRatio,
					intersectionRect: e.intersectionRect,
					isIntersecting: e.isIntersecting,
					rootBounds: e.rootBounds,
					target: e.target,
					time: e.time
				})));
			}, {
				root: n.root ?? null,
				rootMargin: n.rootMargin ?? "0px",
				threshold: n.threshold ?? 0
			}),
			observe: (e, t) => e.observe(t),
			onEntry: (e) => {
				let t = e.at(-1);
				/* v8 ignore next -- defensive: IntersectionObserver always emits at least one entry */
				t && (r.value = t.isIntersecting);
			},
			onPause: () => {
				r.value = !1;
			},
			/* v8 ignore next -- defensive nullish coalesce: entries always populated when shouldStop fires */
			shouldStop: (e) => e.at(-1)?.isIntersecting ?? !1,
			immediate: n.immediate ? (e) => [{
				boundingClientRect: e.getBoundingClientRect(),
				intersectionRatio: 0,
				intersectionRect: new DOMRect(0, 0, 0, 0),
				isIntersecting: !1,
				rootBounds: null,
				target: e,
				time: performance.now()
			}] : void 0
		}),
		isIntersecting: /* @__PURE__ */ en(r)
	};
}
function ff(e, t = {}) {
	let n = /* @__PURE__ */ P(!1), r = /* @__PURE__ */ P(0), { pause: i, resume: a, stop: o, isActive: s, isPaused: c } = df(e, (e) => {
		let t = e.at(-1);
		/* v8 ignore next 4 -- defensive: IntersectionObserver always emits at least one entry */
		t && (n.value = t.isIntersecting, r.value = t.intersectionRatio);
	}, {
		immediate: !0,
		...t
	});
	function l() {
		n.value = !1, r.value = 0, i();
	}
	return {
		isIntersecting: /* @__PURE__ */ en(n),
		intersectionRatio: /* @__PURE__ */ en(r),
		isActive: s,
		isPaused: c,
		pause: l,
		resume: a,
		stop: o
	};
}
// node_modules/@vuetify/v0/dist/composables/toHighlight/index.mjs
function pf(e) {
	let t = e.filter((e) => e[0] < e[1]).toSorted((e, t) => e[0] - t[0]), n = [];
	for (let e of t) {
		let t = n.at(-1);
		t && e[0] <= t[1] ? t[1] = Math.max(t[1], e[1]) : n.push([e[0], e[1]]);
	}
	return n;
}
function mf(e, t) {
	let n = [], r = 0;
	for (let [i, a] of t) r < i && n.push({
		text: e.slice(r, i),
		match: !1
	}), n.push({
		text: e.slice(i, a),
		match: !0
	}), r = a;
	return r < e.length && n.push({
		text: e.slice(r),
		match: !1
	}), n;
}
function hf(e, t, n) {
	let r = [];
	for (let i of (/* @__PURE__ */ Xd(t)).filter(Boolean)) r.push(.../* @__PURE__ */ vd(e, i, n));
	return pf(r);
}
/* #__NO_SIDE_EFFECTS__ */
function gf(e, t, n = {}) {
	let r = I(e), i = I(t), a = I(n.matches), o = I(n.matchAll) ?? !1, s = I(n.ignoreCase) ?? !1, c = I(n.ignoreAccents) ?? !1;
	if (a?.length) return mf(r, pf(a));
	if (i) {
		let e = hf(r, i, {
			matchAll: o,
			ignoreCase: s,
			ignoreAccents: c
		});
		return e.length > 0 ? mf(r, e) : [{
			text: r,
			match: !1
		}];
	}
	return [{
		text: r,
		match: !1
	}];
}
// node_modules/@vuetify/v0/dist/composables/useBreakpoints/index.mjs
var _f = [
	"xs",
	"sm",
	"md",
	"lg",
	"xl",
	"xxl"
];
function vf() {
	return {
		mobileBreakpoint: "lg",
		breakpoints: {
			xs: 0,
			sm: 600,
			md: 840,
			lg: 1145,
			xl: 1545,
			xxl: 2138
		}
	};
}
function yf(e = {}) {
	let { ssr: t, ...n } = e, { mobileBreakpoint: r, breakpoints: i } = /* @__PURE__ */ $u(vf(), n), a = Object.entries(i).toSorted((e, t) => e[1] - t[1]), o = a.map(([e]) => e), s = /* @__PURE__ */ Vu(r) ? r : i[r] ?? i.md, c = t ? t.clientWidth : Mu ? window.innerWidth : 0, l = t ? t.clientHeight ?? 0 : Mu ? window.innerHeight : 0, u = /* @__PURE__ */ P("xs"), d = /* @__PURE__ */ P(c), f = /* @__PURE__ */ P(l), p = /* @__PURE__ */ P(!1), m = /* @__PURE__ */ P(!1), h = /* @__PURE__ */ P(!1), g = /* @__PURE__ */ P(!1), _ = /* @__PURE__ */ P(!1), v = /* @__PURE__ */ P(!1), y = /* @__PURE__ */ P(!1), b = /* @__PURE__ */ P(!1), x = /* @__PURE__ */ P(!1), S = /* @__PURE__ */ P(!1), C = /* @__PURE__ */ P(!1), w = /* @__PURE__ */ P(!1), T = /* @__PURE__ */ P(!1), E = /* @__PURE__ */ P(!1), D = /* @__PURE__ */ P(!1);
	function ee(e, t) {
		let n = "xs";
		for (let r = a.length - 1; r >= 0; r--) {
			let i = a[r][1];
			if (t ? window.matchMedia(`(min-width: ${i}px)`).matches : e >= i) {
				n = a[r][0];
				break;
			}
		}
		let i = o.indexOf(n), c = /* @__PURE__ */ Vu(s) ? t ? !window.matchMedia(`(min-width: ${s}px)`).matches : e < s : i < o.indexOf(r);
		return {
			current: n,
			index: i,
			mobile: c
		};
	}
	function te({ current: e, mobile: t }) {
		let n = _f.indexOf(e);
		u.value = e, p.value = t, m.value = e === "xs", h.value = e === "sm", g.value = e === "md", _.value = e === "lg", v.value = e === "xl", y.value = e === "xxl", b.value = n >= 1, x.value = n >= 2, S.value = n >= 3, C.value = n >= 4, w.value = n <= 1, T.value = n <= 2, E.value = n <= 3, D.value = n <= 4;
	}
	te(ee(c, !t && Mu && Nu));
	let ne = !1;
	function O() {
		!ne && Mu && (ne = !0, Qd("resize", () => {
			re();
		}, { passive: !0 }));
	}
	function re() {
		Mu && (O(), d.value = window.innerWidth, f.value = window.innerHeight, te(ee(d.value, Nu)));
	}
	return t || O(), {
		breakpoints: i,
		mobileBreakpoint: r,
		name: /* @__PURE__ */ $t(u),
		width: /* @__PURE__ */ $t(d),
		height: /* @__PURE__ */ $t(f),
		isMobile: /* @__PURE__ */ $t(p),
		xs: /* @__PURE__ */ $t(m),
		sm: /* @__PURE__ */ $t(h),
		md: /* @__PURE__ */ $t(g),
		lg: /* @__PURE__ */ $t(_),
		xl: /* @__PURE__ */ $t(v),
		xxl: /* @__PURE__ */ $t(y),
		smAndUp: /* @__PURE__ */ $t(b),
		mdAndUp: /* @__PURE__ */ $t(x),
		lgAndUp: /* @__PURE__ */ $t(S),
		xlAndUp: /* @__PURE__ */ $t(C),
		smAndDown: /* @__PURE__ */ $t(w),
		mdAndDown: /* @__PURE__ */ $t(T),
		lgAndDown: /* @__PURE__ */ $t(E),
		xlAndDown: /* @__PURE__ */ $t(D),
		ssr: !!t,
		update: re
	};
}
// node_modules/@vuetify/v0/dist/composables/useRtl/adapters/adapter.mjs
var bf = class {
	dispose;
}, xf = class extends bf {
	setup(e, t, n) {
		if (Mu) {
			if (/* @__PURE__ */ Ku(n)) return;
			let e = n instanceof HTMLElement ? n : /* @__PURE__ */ Bu(n) ? document.querySelector(n) : document.documentElement;
			if (!e) return;
			e.dir = t.isRtl.value ? "rtl" : "ltr", this.dispose = z(t.isRtl, (t) => {
				e.dir = t ? "rtl" : "ltr";
			});
		} else {
			let n = e._context?.provides?.usehead ?? e._context?.provides?.head;
			if (n?.push) {
				let e = n.push({ htmlAttrs: { dir: t.isRtl.value ? "rtl" : "ltr" } }), r = z(t.isRtl, (t) => e.patch?.({ htmlAttrs: { dir: t ? "rtl" : "ltr" } }));
				this.dispose = () => {
					r(), e.dispose?.();
				};
			}
		}
	}
};
// node_modules/@vuetify/v0/dist/composables/useRtl/index.mjs
function Sf(e = {}) {
	let t = e.adapter ?? new xf(), n = /* @__PURE__ */ P(e.default ?? !1);
	function r() {
		n.value = !n.value;
	}
	return {
		isRtl: n,
		toggle: r,
		adapter: t,
		dispose: () => t.dispose?.()
	};
}
// node_modules/vuetify/lib/util/globals.js
var Cf = typeof window < "u", wf = Cf && "IntersectionObserver" in window, Tf = Cf && ("ontouchstart" in window || window.navigator.maxTouchPoints > 0);
Cf && "EyeDropper" in window;
var Ef = Cf && "matchMedia" in window && /* @__PURE__ */ zu(window.matchMedia), Df = () => Ef && window.matchMedia("(prefers-reduced-motion: reduce)").matches, Of = Cf && CSS?.supports?.("-webkit-backdrop-filter", "none"), kf = Cf && CSS?.supports?.("field-sizing", "content");
// node_modules/vuetify/lib/util/helpers.js
function Af(e, t, n) {
	let r = t.length - 1;
	if (r < 0) return /* @__PURE__ */ Ju(e) ? n : e;
	for (let i = 0; i < r; i++) {
		if (/* @__PURE__ */ qu(e)) return n;
		e = e[t[i]];
	}
	return /* @__PURE__ */ qu(e) || e[t[r]] === void 0 ? n : e[t[r]];
}
function jf(e, t, n) {
	return /* @__PURE__ */ qu(e) || !t || !/* @__PURE__ */ Bu(t) ? n : /* @__PURE__ */ Ju(e[t]) ? (t = t.replace(/\[(\w+)\]/g, ".$1"), t = t.replace(/^\./, ""), Af(e, t.split("."), n)) : e[t];
}
function Mf(e, t, n) {
	if (t === !0) return /* @__PURE__ */ Ju(e) ? n : e;
	if (/* @__PURE__ */ qu(t) || /* @__PURE__ */ Hu(t)) return n;
	if (e !== Object(e)) {
		if (!/* @__PURE__ */ zu(t)) return n;
		let r = t(e, n);
		return r === void 0 ? n : r;
	}
	if (/* @__PURE__ */ Bu(t)) return jf(e, t, n);
	if (Array.isArray(t)) return Af(e, t, n);
	if (!/* @__PURE__ */ zu(t)) return n;
	let r = t(e, n);
	return r === void 0 ? n : r;
}
function Nf(e) {
	return /* @__PURE__ */ Bu(e) && e.endsWith("%");
}
function Pf(e, t = 0) {
	return Nf(e) ? parseFloat(e) / 100 * t : parseFloat(String(e)) || 0;
}
function Z(e, t = "px") {
	if (/* @__PURE__ */ qu(e) || e === "") return;
	let n = Number(e);
	if (isNaN(n)) return String(e);
	if (isFinite(n)) return `${n}${t}`;
}
function Ff(e) {
	let t;
	return !!e && typeof e == "object" && ((t = Object.getPrototypeOf(e)) === Object.prototype || !t);
}
function If(e) {
	if (e && "$el" in e) {
		let t = e.$el;
		return t?.nodeType === Node.TEXT_NODE ? t.nextElementSibling : t;
	}
	return e;
}
Object.freeze({
	enter: 13,
	tab: 9,
	delete: 46,
	esc: 27,
	space: 32,
	up: 38,
	down: 40,
	left: 37,
	right: 39,
	end: 35,
	home: 36,
	del: 46,
	backspace: 8,
	insert: 45,
	pageup: 33,
	pagedown: 34,
	shift: 16
});
var Lf = Object.freeze({
	enter: "Enter",
	tab: "Tab",
	delete: "Delete",
	esc: "Escape",
	space: "Space",
	up: "ArrowUp",
	down: "ArrowDown",
	left: "ArrowLeft",
	right: "ArrowRight",
	end: "End",
	home: "Home",
	del: "Delete",
	backspace: "Backspace",
	insert: "Insert",
	pageup: "PageUp",
	pagedown: "PageDown",
	shift: "Shift"
});
function Rf(e) {
	return Object.keys(e);
}
function zf(e, t) {
	return t.every((t) => e.hasOwnProperty(t));
}
function Bf(e, t) {
	let n = {};
	for (let r of t) Object.prototype.hasOwnProperty.call(e, r) && (n[r] = e[r]);
	return n;
}
function Vf(e, t, n) {
	let r = Object.create(null), i = Object.create(null);
	for (let a in e) t.some((e) => e instanceof RegExp ? e.test(a) : e === a) && !n?.some((e) => e === a) ? r[a] = e[a] : i[a] = e[a];
	return [r, i];
}
function Hf(e, t) {
	let n = { ...e };
	return t.forEach((e) => delete n[e]), n;
}
var Uf = /^on[^a-z]/, Wf = (e) => Uf.test(e), Gf = /* @__PURE__ */ "onAfterscriptexecute.onAnimationcancel.onAnimationend.onAnimationiteration.onAnimationstart.onAuxclick.onBeforeinput.onBeforescriptexecute.onChange.onClick.onCompositionend.onCompositionstart.onCompositionupdate.onContextmenu.onCopy.onCut.onDblclick.onFocusin.onFocusout.onFullscreenchange.onFullscreenerror.onGesturechange.onGestureend.onGesturestart.onGotpointercapture.onInput.onKeydown.onKeypress.onKeyup.onLostpointercapture.onMousedown.onMousemove.onMouseout.onMouseover.onMouseup.onMousewheel.onPaste.onPointercancel.onPointerdown.onPointerenter.onPointerleave.onPointermove.onPointerout.onPointerover.onPointerup.onReset.onSelect.onSubmit.onTouchcancel.onTouchend.onTouchmove.onTouchstart.onTransitioncancel.onTransitionend.onTransitionrun.onTransitionstart.onWheel".split(".");
function Kf(e) {
	let [t, n] = Vf(e, [Uf]), r = Hf(t, Gf), [i, a] = Vf(n, [
		"class",
		"style",
		"id",
		"inert",
		/^data-/
	]);
	return Object.assign(i, t), Object.assign(a, r), [i, a];
}
function qf(e) {
	return /* @__PURE__ */ qu(e) ? [] : Array.isArray(e) ? e : [e];
}
function Jf(e, t) {
	let n = 0, r = (...r) => {
		clearTimeout(n), n = setTimeout(() => e(...r), F(t));
	};
	return r.clear = () => {
		clearTimeout(n);
	}, r.immediate = e, r;
}
function Yf(e, t = 0, n = 1) {
	return Math.max(t, Math.min(n, e));
}
function Xf(e, t, n, r) {
	return /* @__PURE__ */ zu(e) ? e({
		value: t,
		max: n,
		percent: r
	}) : e.replaceAll("[value]", String(t)).replaceAll("[max]", String(n)).replaceAll("[percent]", String(Math.round(r)));
}
function Zf(e) {
	let t = e.toString().trim();
	return t.includes(".") ? t.length - t.indexOf(".") - 1 : 0;
}
function Qf(e, t, n = "0") {
	return e + n.repeat(Math.max(0, t - e.length));
}
function $f(e, t, n = "0") {
	return n.repeat(Math.max(0, t - e.length)) + e;
}
function ep(e, t = 1) {
	let n = [], r = 0;
	for (; r < e.length;) n.push(e.substr(r, t)), r += t;
	return n;
}
function tp(e = {}, t = {}, n, r) {
	let i = {};
	for (let t in e) i[t] = e[t];
	for (let a in t) {
		let o = t[a];
		if (r && !r(a, o)) continue;
		let s = e[a];
		i[a] = Ff(s) && Ff(o) ? tp(s, o, n, r) : n && Array.isArray(s) && Array.isArray(o) ? n(s, o) : o;
	}
	return i;
}
function np(e) {
	return e.map((e) => e.type === V ? np(e.children) : e).flat();
}
function rp(e = "") {
	if (rp.cache.has(e)) return rp.cache.get(e);
	let t = e.replace(/[^a-z]/gi, "-").replace(/\B([A-Z])/g, "-$1").toLowerCase();
	return rp.cache.set(e, t), t;
}
rp.cache = /* @__PURE__ */ new Map();
function ip(e, t) {
	if (!t || typeof t != "object") return [];
	if (Array.isArray(t)) return t.map((t) => ip(e, t)).flat(1);
	if (t.suspense) return ip(e, t.ssContent);
	if (Array.isArray(t.children)) return t.children.map((t) => ip(e, t)).flat(1);
	if (t.component) {
		if (Object.getOwnPropertyDescriptor(t.component.provides, e)) return [t.component];
		if (t.component.subTree) return ip(e, t.component.subTree).flat(1);
	}
	return [];
}
var ap = class {
	#e = [];
	#t = 0;
	constructor(e) {
		this.size = e;
	}
	get isFull() {
		return this.#e.length === this.size;
	}
	push(e) {
		this.#e[this.#t] = e, this.#t = (this.#t + 1) % this.size;
	}
	values() {
		return this.#e.slice(this.#t).concat(this.#e.slice(0, this.#t));
	}
	clear() {
		this.#e.length = 0, this.#t = 0;
	}
};
function op(e) {
	let t = X(e), n = {};
	for (let e in t.value) n[e] = /* @__PURE__ */ L(() => t.value[e]);
	return n;
}
function sp(e, t) {
	return e.includes(t);
}
function cp(e) {
	return e[2].toLowerCase() + e.slice(3);
}
var lp = () => [Function, Array];
function up(e, t) {
	return t = "on" + ie(t), !!(e[t] || e[`${t}Once`] || e[`${t}Capture`] || e[`${t}OnceCapture`] || e[`${t}CaptureOnce`]);
}
function dp(e, ...t) {
	if (Array.isArray(e)) for (let n of e) n(...t);
	else /* @__PURE__ */ zu(e) && e(...t);
}
function fp(e, t = !0) {
	let n = [
		"button",
		"[href]",
		"input:not([type=\"hidden\"])",
		"select",
		"textarea",
		"details:not(:has(> summary))",
		"details > summary",
		"[tabindex]",
		"[contenteditable]:not([contenteditable=\"false\"])",
		"audio[controls]",
		"video[controls]"
	].map((e) => `${e}${t ? ":not([tabindex=\"-1\"])" : ""}:not([disabled], [inert])`).join(", "), r;
	try {
		r = [...e.querySelectorAll(n)];
	} catch (e) {
		return Au(String(e)), [];
	}
	return r.filter((e) => !e.closest("[inert]")).filter((e) => !!e.offsetParent || e.getClientRects().length > 0).filter((e) => !e.parentElement?.closest("details:not([open])") || e.tagName === "SUMMARY" && e.parentElement?.tagName === "DETAILS");
}
function pp() {
	let e = document.activeElement;
	for (; e?.shadowRoot?.activeElement;) e = e.shadowRoot.activeElement;
	return e;
}
function mp(e, t, n) {
	let r, i = e.indexOf(pp());
	if (i < 0) {
		let n = (t === "prev" ? e.at(-1) : e[0])?.getAttribute("role") ?? "";
		["option", "listbox"].includes(n) && (i = e.findIndex((e) => e.getAttribute("role") === "option" && e.getAttribute("aria-selected") === "true"));
	}
	let a = t === "next" ? 1 : -1;
	do
		i += a, r = e[i];
	while ((!r || !r.offsetParent || !(n?.(r) ?? !0)) && i < e.length && i >= 0);
	return r;
}
function hp(e, t, n) {
	let r = fp(e);
	if (/* @__PURE__ */ qu(t)) {
		let t = pp();
		e !== t && e.contains(t) || r[0]?.focus(n);
	} else if (t === "first") r[0]?.focus(n);
	else if (t === "last") r.at(-1)?.focus(n);
	else if (/* @__PURE__ */ Vu(t)) r[t]?.focus(n);
	else {
		let i = mp(r, t);
		i ? i.focus(n) : hp(e, t === "next" ? "first" : "last", n);
	}
}
function gp(e) {
	return /* @__PURE__ */ Ku(e) || /* @__PURE__ */ Ju(e) || /* @__PURE__ */ Bu(e) && e.trim() === "";
}
function _p() {}
function vp(e, t) {
	if (!(Cf && typeof CSS < "u" && CSS.supports !== void 0 && CSS.supports(`selector(${t})`))) return null;
	try {
		return !!e && e.matches(t);
	} catch {
		return null;
	}
}
function yp(e) {
	return !e.isTrusted || !!vp(e.target, ":autofill") || !!vp(e.target, ":-webkit-autofill");
}
function bp(e) {
	return e.some((e) => _s(e) ? e.type === ls ? !1 : e.type !== V || bp(e.children) : !0) ? e : null;
}
function xp(e, t) {
	if (!Cf || e === 0) return t(), () => {};
	let n = window.setTimeout(t, e);
	return () => window.clearTimeout(n);
}
function Sp() {
	let e = /* @__PURE__ */ P(), t = (t) => {
		e.value = t;
	};
	return Object.defineProperty(t, "value", {
		enumerable: !0,
		get: () => e.value,
		set: (t) => e.value = t
	}), Object.defineProperty(t, "el", {
		enumerable: !0,
		get: () => If(e.value)
	}), t;
}
function Cp(e) {
	let t = e.key.length === 1, n = !e.ctrlKey && !e.metaKey && !e.altKey;
	return t && n;
}
function wp(e) {
	return /* @__PURE__ */ Bu(e) || /* @__PURE__ */ Vu(e) || /* @__PURE__ */ Hu(e) || typeof e == "bigint";
}
function Tp(e) {
	let t = {};
	for (let n in e) t[O(n)] = e[n];
	return t;
}
function Ep(e) {
	let t = ["checked", "disabled"];
	return Object.fromEntries(Object.entries(e).filter(([e, n]) => t.includes(e) ? !!n : !/* @__PURE__ */ Ju(n)));
}
// node_modules/vuetify/lib/util/anchor.js
var Dp = ["top", "bottom"], Op = [
	"start",
	"end",
	"left",
	"right"
];
function kp(e, t) {
	let [n, r] = e.split(" ");
	return r ||= sp(Dp, n) ? "start" : sp(Op, n) ? "top" : "center", {
		side: Ap(n, t),
		align: Ap(r, t)
	};
}
function Ap(e, t) {
	return e === "start" ? t ? "right" : "left" : e === "end" ? t ? "left" : "right" : e;
}
function jp(e) {
	return {
		side: {
			center: "center",
			top: "bottom",
			bottom: "top",
			left: "right",
			right: "left"
		}[e.side],
		align: e.align
	};
}
function Mp(e) {
	return {
		side: e.side,
		align: {
			center: "center",
			top: "bottom",
			bottom: "top",
			left: "right",
			right: "left"
		}[e.align]
	};
}
function Np(e) {
	return {
		side: e.align,
		align: e.side
	};
}
function Pp(e) {
	return sp(Dp, e.side) ? "y" : "x";
}
// node_modules/vuetify/lib/util/box.js
var Fp = class {
	constructor(e) {
		if (/* @__PURE__ */ Gu(e)) {
			let t = document.body.currentCSSZoom ?? 1, n = 1 + (1 - t) / t, { x: r, y: i, width: a, height: o } = e.getBoundingClientRect();
			this.x = r * n, this.y = i * n, this.width = a * n, this.height = o * n;
		} else this.x = e.x, this.y = e.y, this.width = e.width, this.height = e.height;
	}
	get top() {
		return this.y;
	}
	get bottom() {
		return this.y + this.height;
	}
	get left() {
		return this.x;
	}
	get right() {
		return this.x + this.width;
	}
};
function Ip(e, t) {
	return {
		x: {
			before: Math.max(0, t.left - e.left),
			after: Math.max(0, e.right - t.right)
		},
		y: {
			before: Math.max(0, t.top - e.top),
			after: Math.max(0, e.bottom - t.bottom)
		}
	};
}
function Lp(e) {
	if (Array.isArray(e)) {
		let t = document.body.currentCSSZoom ?? 1, n = 1 + (1 - t) / t;
		return new Fp({
			x: e[0] * n,
			y: e[1] * n,
			width: 0 * n,
			height: 0 * n
		});
	}
	return new Fp(e);
}
function Rp(e) {
	if (e === document.documentElement) {
		if (visualViewport) {
			let e = document.body.clientWidth, t = document.body.currentCSSZoom ?? (e ? document.documentElement.clientWidth / e : 1);
			return new Fp({
				x: visualViewport.scale > 1 || Of ? 0 : visualViewport.offsetLeft,
				y: visualViewport.scale > 1 || Of ? 0 : visualViewport.offsetTop,
				width: document.documentElement.clientWidth / t,
				height: document.documentElement.clientHeight / t
			});
		}
		return new Fp({
			x: 0,
			y: 0,
			width: document.documentElement.clientWidth,
			height: document.documentElement.clientHeight
		});
	}
	return new Fp(e);
}
// node_modules/vuetify/lib/util/animation.js
function zp(e) {
	let t = new Fp(e), n = getComputedStyle(e), r = n.transform;
	if (r) {
		let i, a, o, s, c;
		if (r.startsWith("matrix3d(")) i = r.slice(9, -1).split(/, /), a = Number(i[0]), o = Number(i[5]), s = Number(i[12]), c = Number(i[13]);
		else if (r.startsWith("matrix(")) i = r.slice(7, -1).split(/, /), a = Number(i[0]), o = Number(i[3]), s = Number(i[4]), c = Number(i[5]);
		else return new Fp(t);
		let l = n.transformOrigin;
		return new Fp({
			x: t.x - s - (1 - a) * parseFloat(l),
			y: t.y - c - (1 - o) * parseFloat(l.slice(l.indexOf(" ") + 1)),
			width: a ? t.width / a : e.offsetWidth + 1,
			height: o ? t.height / o : e.offsetHeight + 1
		});
	}
	return new Fp(t);
}
function Bp(e, t, n) {
	if (e.animate === void 0) return { finished: Promise.resolve() };
	let r;
	try {
		r = e.animate(t, n);
	} catch {
		return { finished: Promise.resolve() };
	}
	return r.finished === void 0 && (r.finished = new Promise((e) => {
		r.onfinish = () => {
			e(r);
		};
	})), r;
}
// node_modules/vuetify/lib/util/bindProps.js
var Vp = /* @__PURE__ */ new WeakMap();
function Hp(e, t) {
	Object.keys(t).forEach((n) => {
		if (Wf(n)) {
			let r = cp(n), i = Vp.get(e);
			if (/* @__PURE__ */ qu(t[n])) i?.forEach((t) => {
				let [n, a] = t;
				n === r && (e.removeEventListener(r, a), i.delete(t));
			});
			else if (!i || ![...i].some((e) => e[0] === r && e[1] === t[n])) {
				e.addEventListener(r, t[n]);
				let a = i || /* @__PURE__ */ new Set();
				a.add([r, t[n]]), Vp.has(e) || Vp.set(e, a);
			}
		} else /* @__PURE__ */ qu(t[n]) ? e.removeAttribute(n) : e.setAttribute(n, t[n]);
	});
}
function Up(e, t) {
	Object.keys(t).forEach((t) => {
		if (Wf(t)) {
			let n = cp(t), r = Vp.get(e);
			r?.forEach((t) => {
				let [i, a] = t;
				i === n && (e.removeEventListener(n, a), r.delete(t));
			});
		} else e.removeAttribute(t);
	});
}
// node_modules/vuetify/lib/util/color/APCA.js
var Wp = 2.4, Gp = .2126729, Kp = .7151522, qp = .072175, Jp = .55, Yp = .58, Xp = .57, Zp = .62, Qp = .03, $p = 1.45, em = 5e-4, tm = 1.25, nm = 1.25, rm = .078, im = 12.82051282051282, am = .06, om = .001;
function sm(e, t) {
	let n = (e.r / 255) ** Wp, r = (e.g / 255) ** Wp, i = (e.b / 255) ** Wp, a = (t.r / 255) ** Wp, o = (t.g / 255) ** Wp, s = (t.b / 255) ** Wp, c = n * Gp + r * Kp + i * qp, l = a * Gp + o * Kp + s * qp;
	if (c <= Qp && (c += (Qp - c) ** $p), l <= Qp && (l += (Qp - l) ** $p), Math.abs(l - c) < em) return 0;
	let u;
	if (l > c) {
		let e = (l ** Jp - c ** Yp) * tm;
		u = e < om ? 0 : e < rm ? e - e * im * am : e - am;
	} else {
		let e = (l ** Zp - c ** Xp) * nm;
		u = e > -.001 ? 0 : e > -.078 ? e - e * im * am : e + am;
	}
	return u * 100;
}
// node_modules/vuetify/lib/util/color/transformCIELAB.js
var cm = .20689655172413793, lm = (e) => e > cm ** 3 ? Math.cbrt(e) : e / (3 * cm ** 2) + 4 / 29, um = (e) => e > cm ? e ** 3 : 3 * cm ** 2 * (e - 4 / 29);
function dm(e) {
	let t = lm, n = t(e[1]);
	return [
		116 * n - 16,
		500 * (t(e[0] / .95047) - n),
		200 * (n - t(e[2] / 1.08883))
	];
}
function fm(e) {
	let t = um, n = (e[0] + 16) / 116;
	return [
		t(n + e[1] / 500) * .95047,
		t(n),
		t(n - e[2] / 200) * 1.08883
	];
}
// node_modules/vuetify/lib/util/color/transformSRGB.js
var pm = [
	[
		3.2406,
		-1.5372,
		-.4986
	],
	[
		-.9689,
		1.8758,
		.0415
	],
	[
		.0557,
		-.204,
		1.057
	]
], mm = (e) => e <= .0031308 ? e * 12.92 : 1.055 * e ** (1 / 2.4) - .055, hm = [
	[
		.4124,
		.3576,
		.1805
	],
	[
		.2126,
		.7152,
		.0722
	],
	[
		.0193,
		.1192,
		.9505
	]
], gm = (e) => e <= .04045 ? e / 12.92 : ((e + .055) / 1.055) ** 2.4;
function _m(e) {
	let t = [
		,
		,
		,
	], n = mm, r = pm;
	for (let i = 0; i < 3; ++i) t[i] = Math.round(Yf(n(r[i][0] * e[0] + r[i][1] * e[1] + r[i][2] * e[2])) * 255);
	return {
		r: t[0],
		g: t[1],
		b: t[2]
	};
}
function vm({ r: e, g: t, b: n }) {
	let r = [
		0,
		0,
		0
	], i = gm, a = hm;
	e = i(e / 255), t = i(t / 255), n = i(n / 255);
	for (let i = 0; i < 3; ++i) r[i] = a[i][0] * e + a[i][1] * t + a[i][2] * n;
	return r;
}
// node_modules/vuetify/lib/util/colorUtils.js
function ym(e) {
	return !!e && /^(#|var\(--|(rgb|hsl)a?\()/.test(e);
}
function bm(e) {
	return ym(e) && !/^((rgb|hsl)a?\()?var\(--/.test(e);
}
var xm = /^(?<fn>(?:rgb|hsl)a?)\((?<values>.+)\)/, Sm = {
	rgb: (e, t, n, r) => ({
		r: e,
		g: t,
		b: n,
		a: r
	}),
	rgba: (e, t, n, r) => ({
		r: e,
		g: t,
		b: n,
		a: r
	}),
	hsl: (e, t, n, r) => Tm({
		h: e,
		s: t,
		l: n,
		a: r
	}),
	hsla: (e, t, n, r) => Tm({
		h: e,
		s: t,
		l: n,
		a: r
	}),
	hsv: (e, t, n, r) => wm({
		h: e,
		s: t,
		v: n,
		a: r
	}),
	hsva: (e, t, n, r) => wm({
		h: e,
		s: t,
		v: n,
		a: r
	})
};
function Cm(e) {
	if (/* @__PURE__ */ Vu(e)) return (isNaN(e) || e < 0 || e > 16777215) && ku(`'${e}' is not a valid hex color`), {
		r: (e & 16711680) >> 16,
		g: (e & 65280) >> 8,
		b: e & 255
	};
	if (/* @__PURE__ */ Bu(e) && xm.test(e)) {
		let { groups: t } = e.match(xm), { fn: n, values: r } = t, i = r.split(/,\s*|\s*\/\s*|\s+/).map((e, t) => e.endsWith("%") || t > 0 && t < 3 && [
			"hsl",
			"hsla",
			"hsv",
			"hsva"
		].includes(n) ? parseFloat(e) / 100 : parseFloat(e));
		return Sm[n](...i);
	}
	if (/* @__PURE__ */ Bu(e)) {
		let t = e.startsWith("#") ? e.slice(1) : e;
		[3, 4].includes(t.length) ? t = t.split("").map((e) => e + e).join("") : [6, 8].includes(t.length) || ku(`'${e}' is not a valid hex(a) color`);
		let n = parseInt(t, 16);
		return (isNaN(n) || n < 0 || n > 4294967295) && ku(`'${e}' is not a valid hex(a) color`), km(t);
	}
	if (/* @__PURE__ */ Uu(e)) {
		if (zf(e, [
			"r",
			"g",
			"b"
		])) return e;
		if (zf(e, [
			"h",
			"s",
			"l"
		])) return wm(Em(e));
		if (zf(e, [
			"h",
			"s",
			"v"
		])) return wm(e);
	}
	throw TypeError(`Invalid color: ${/* @__PURE__ */ qu(e) ? e : String(e) || e.constructor.name}\nExpected #hex, #hexa, rgb(), rgba(), hsl(), hsla(), object or number`);
}
function wm(e) {
	let { h: t, s: n, v: r, a: i } = e, a = (e) => {
		let i = (e + t / 60) % 6;
		return r - r * n * Math.max(Math.min(i, 4 - i, 1), 0);
	}, o = [
		a(5),
		a(3),
		a(1)
	].map((e) => Math.round(e * 255));
	return {
		r: o[0],
		g: o[1],
		b: o[2],
		a: i
	};
}
function Tm(e) {
	return wm(Em(e));
}
function Em(e) {
	let { h: t, s: n, l: r, a: i } = e, a = r + n * Math.min(r, 1 - r);
	return {
		h: t,
		s: a === 0 ? 0 : 2 - 2 * r / a,
		v: a,
		a: i
	};
}
function Dm(e) {
	let t = Math.round(e).toString(16);
	return ("00".substr(0, 2 - t.length) + t).toUpperCase();
}
function Om({ r: e, g: t, b: n, a: r }) {
	return `#${[
		Dm(e),
		Dm(t),
		Dm(n),
		/* @__PURE__ */ Vu(r) ? Dm(Math.round(r * 255)) : ""
	].join("")}`;
}
function km(e) {
	e = Am(e);
	let [t, n, r, i] = ep(e, 2).map((e) => parseInt(e, 16));
	return i = /* @__PURE__ */ Vu(i) ? i / 255 : i, {
		r: t,
		g: n,
		b: r,
		a: i
	};
}
function Am(e) {
	return e.startsWith("#") && (e = e.slice(1)), e = e.replace(/([^0-9a-f])/gi, "F"), (e.length === 3 || e.length === 4) && (e = e.split("").map((e) => e + e).join("")), e.length !== 6 && (e = Qf(Qf(e, 6), 8, "F")), e;
}
function jm(e, t) {
	let n = dm(vm(e));
	return n[0] += t * 10, _m(fm(n));
}
function Mm(e, t) {
	let n = dm(vm(e));
	return n[0] -= t * 10, _m(fm(n));
}
function Nm(e) {
	return vm(Cm(e))[1];
}
function Pm(e) {
	let t = Math.abs(sm(Cm(0), Cm(e)));
	return Math.abs(sm(Cm(16777215), Cm(e))) > Math.min(t, 50);
}
// node_modules/vuetify/lib/util/propsFactory.js
function Q(e, t) {
	return (n) => Object.keys(e).reduce((r, i) => {
		let a = /* @__PURE__ */ Uu(e[i]) ? e[i] : { type: e[i] };
		return r[i] = n && i in n ? {
			...a,
			default: n[i]
		} : a, t && !r[i].source && (r[i].source = t), r;
	}, {});
}
// node_modules/vuetify/lib/composables/component.js
var Fm = Q({
	class: [
		String,
		Array,
		Object
	],
	style: {
		type: [
			String,
			Array,
			Object
		],
		default: null
	}
}, "component");
// node_modules/vuetify/lib/util/getCurrentInstance.js
function Im(e, t) {
	let n = Fs();
	if (!n) throw Error(`[Vuetify] ${e} ${t || "must be called from inside a setup function"}`);
	return n;
}
function Lm(e = "composables") {
	let t = Im(e).type;
	return rp(t?.aliasName || t?.name);
}
// node_modules/vuetify/lib/util/injectSelf.js
function Rm(e, t = Im("injectSelf")) {
	let { provides: n } = t;
	if (n && e in n) return n[e];
}
// node_modules/vuetify/lib/composables/defaults.js
var zm = Symbol.for("vuetify:defaults"), Bm = Symbol.for("vuetify:defaults:root");
function Vm(e) {
	return /* @__PURE__ */ N(e);
}
function Hm() {
	let e = br(zm);
	if (!e) throw Error("[Vuetify] Could not find defaults instance");
	return e;
}
function Um(e, t) {
	let n = Hm(), r = br(Bm, null), i = /* @__PURE__ */ N(e), a = X(() => {
		if (F(t?.disabled)) return n.value;
		let e = F(t?.scoped), a = F(t?.reset), o = F(t?.root);
		if (!i.value && !(e || a || o)) return n.value;
		let s = tp(i.value, { prev: n.value });
		if (e) return s;
		if (a || o) {
			let e = Number(a || Infinity), t = /* @__PURE__ */ Bu(o) ? s.prev?.[o] : void 0;
			o && r?.value && (s = r.value);
			for (let t = 0; t <= e && s && "prev" in s; t++) s = s.prev;
			return s && t && (s = tp(tp(s, { prev: s }), t)), s;
		}
		return s.prev ? tp(s.prev, s, void 0, (e, t) => t !== void 0) : s;
	});
	return yr(zm, a), a;
}
function Wm(e) {
	let t = Im("injectNestedDefaults"), n = Hm(), r = t.props._as ?? t.type.name;
	return /* @__PURE__ */ L(() => n.value?.[r]?.[e]);
}
function Gm(e, t) {
	return e.props && (e.props[t] !== void 0 || e.props[rp(t)] !== void 0);
}
function Km(e = {}, t, n = Hm()) {
	let r = Im("useDefaults");
	if (t = t ?? r.type.name ?? r.type.__name, !t) throw Error("[Vuetify] Could not determine component name");
	let i = X(() => n.value?.[e._as ?? t]), a = new Proxy(e, { get(e, t) {
		let a = Reflect.get(e, t);
		if (t === "class" || t === "style") return [i.value?.[t], a].filter((e) => e != null);
		if (Gm(r.vnode, t)) return a;
		let o = i.value?.[t];
		if (o !== void 0) return o;
		let s = n.value?.global?.[t];
		return s === void 0 ? a : s;
	} }), o = /* @__PURE__ */ P();
	wr(() => {
		if (i.value) {
			let e = Object.entries(i.value).filter(([e]) => e.startsWith(e[0].toUpperCase()));
			o.value = e.length ? Object.fromEntries(e) : void 0;
		} else o.value = void 0;
	});
	function s() {
		let e = Rm(zm, r);
		yr(zm, X(() => o.value ? tp(e?.value ?? {}, o.value) : e?.value));
	}
	return {
		props: a,
		provideSubDefaults: s
	};
}
// node_modules/vuetify/lib/util/defineComponent.js
function qm(e) {
	if (e._setup = e._setup ?? e.setup, !e.name) return ku("The component is missing an explicit name, unable to generate default prop value"), e;
	if (e._setup) {
		e.props = Q(e.props ?? {}, e.name)();
		let t = Object.keys(e.props).filter((e) => e !== "class" && e !== "style");
		e.filterProps = function(e) {
			return Bf(e, t);
		}, e.props._as = String, e.setup = function(t, n) {
			let r = Hm();
			if (!r.value) return e._setup(t, n);
			let { props: i, provideSubDefaults: a } = Km(t, t._as ?? e.name, r), o = e._setup(i, n);
			return a(), o;
		};
	}
	return e;
}
function $(e = !0) {
	return (t) => (e ? qm : ai)(t);
}
function Jm(e, t) {
	return t.props = e, t;
}
// node_modules/vuetify/lib/util/createSimpleFunctional.js
function Ym(e, t = "div", n) {
	return $()({
		name: n ?? ie(O(e.replace(/__/g, "-"))),
		props: {
			tag: {
				type: String,
				default: t
			},
			...Fm()
		},
		setup(t, { slots: n }) {
			return () => tc(t.tag, {
				class: [e, t.class],
				style: t.style
			}, n.default?.());
		}
	});
}
// node_modules/vuetify/lib/util/deepEqual.js
function Xm(e, t, n, r) {
	if (!n || wp(e) || wp(t)) return;
	let i = n.get(e);
	if (i) i.set(t, r);
	else {
		let i = /* @__PURE__ */ new WeakMap();
		i.set(t, r), n.set(e, i);
	}
}
function Zm(e, t, n) {
	if (!n || wp(e) || wp(t)) return null;
	let r = n.get(e)?.get(t);
	if (/* @__PURE__ */ Hu(r)) return r;
	let i = n.get(t)?.get(e);
	return /* @__PURE__ */ Hu(i) ? i : null;
}
function Qm(e, t, n = /* @__PURE__ */ new WeakMap()) {
	if (e === t) return !0;
	if (e instanceof Date && t instanceof Date && e.getTime() !== t.getTime() || e !== Object(e) || t !== Object(t)) return !1;
	let r = Object.keys(e);
	return r.length === Object.keys(t).length ? Zm(e, t, n) || (Xm(e, t, n, !0), r.every((r) => Qm(e[r], t[r], n))) : !1;
}
// node_modules/vuetify/lib/util/dom.js
function $m(e) {
	/* istanbul ignore next */
	if (!/* @__PURE__ */ zu(e.getRootNode)) {
		for (; e.parentNode;) e = e.parentNode;
		return e === document ? document : null;
	}
	let t = e.getRootNode();
	return t !== document && t.getRootNode({ composed: !0 }) !== document ? null : t;
}
// node_modules/vuetify/lib/util/easing.js
var eh = "cubic-bezier(0.4, 0, 0.2, 1)", th = "cubic-bezier(0.0, 0, 0.2, 1)", nh = "cubic-bezier(0.4, 0, 1, 1)", rh = {
	linear: (e) => e,
	easeInQuad: (e) => e ** 2,
	easeOutQuad: (e) => e * (2 - e),
	easeInOutQuad: (e) => e < .5 ? 2 * e ** 2 : -1 + (4 - 2 * e) * e,
	easeInCubic: (e) => e ** 3,
	easeOutCubic: (e) => --e ** 3 + 1,
	easeInOutCubic: (e) => e < .5 ? 4 * e ** 3 : (e - 1) * (2 * e - 2) * (2 * e - 2) + 1,
	easeInQuart: (e) => e ** 4,
	easeOutQuart: (e) => 1 - --e ** 4,
	easeInOutQuart: (e) => e < .5 ? 8 * e ** 4 : 1 - 8 * --e ** 4,
	easeInQuint: (e) => e ** 5,
	easeOutQuint: (e) => 1 + --e ** 5,
	easeInOutQuint: (e) => e < .5 ? 16 * e ** 5 : 1 + 16 * --e ** 5,
	instant: (e) => 1
};
// node_modules/vuetify/lib/util/events.js
function ih(e, t, n) {
	return Object.keys(e).filter((e) => Wf(e) && e.endsWith(t)).reduce((r, i) => (r[i.slice(0, -t.length)] = (t) => dp(e[i], t, n(t)), r), {});
}
// node_modules/vuetify/lib/util/getScrollParent.js
function ah(e, t = !1) {
	for (; e;) {
		if (t ? ch(e) : sh(e)) return e;
		e = e.parentElement;
	}
	return document.scrollingElement;
}
function oh(e, t) {
	let n = [];
	if (t && e && !t.contains(e)) return n;
	for (; e && (sh(e) && n.push(e), e !== t);) e = e.parentElement;
	return n;
}
function sh(e) {
	if (!e || e.nodeType !== Node.ELEMENT_NODE) return !1;
	let t = window.getComputedStyle(e), n = t.overflowY === "scroll" || t.overflowY === "auto" && e.scrollHeight > e.clientHeight, r = t.overflowX === "scroll" || t.overflowX === "auto" && e.scrollWidth > e.clientWidth;
	return n || r;
}
function ch(e) {
	if (!e || e.nodeType !== Node.ELEMENT_NODE) return !1;
	let t = window.getComputedStyle(e);
	return ["scroll", "auto"].includes(t.overflowY);
}
// node_modules/vuetify/lib/util/isFixedPosition.js
function lh(e) {
	for (; e;) {
		if (window.getComputedStyle(e).position === "fixed") return !0;
		e = e.offsetParent;
	}
	return !1;
}
// node_modules/vuetify/lib/util/useRender.js
function uh(e) {
	let t = Im("useRender");
	t.render = e;
}
// node_modules/vuetify/lib/util/throttle.js
function dh(e, t, n = {
	leading: !0,
	trailing: !0
}) {
	let r = 0, i = 0, a = !1, o = 0;
	function s() {
		clearTimeout(r), a = !1, o = 0;
	}
	let c = (...c) => {
		clearTimeout(r);
		let l = Date.now();
		o ||= l;
		let u = l - Math.max(o, i);
		function d() {
			i = Date.now(), r = setTimeout(s, t), e(...c);
		}
		a ? u >= t ? d() : n.trailing && (r = setTimeout(d, t - u)) : (a = !0, n.leading && d());
	};
	return c.clear = s, c.immediate = e, c;
}
// node_modules/vuetify/lib/composables/icons.js
var fh = [
	String,
	Function,
	Object,
	Array
], ph = Symbol.for("vuetify:icons"), mh = Q({
	icon: { type: fh },
	tag: {
		type: [
			String,
			Object,
			Function
		],
		required: !0
	}
}, "icon"), hh = $()({
	name: "VComponentIcon",
	props: mh(),
	setup(e, { slots: t }) {
		return () => {
			let n = e.icon;
			return K(e.tag, null, { default: () => [e.icon ? K(n, null, null) : t.default?.()] });
		};
	}
}), gh = qm({
	name: "VSvgIcon",
	inheritAttrs: !1,
	props: mh(),
	setup(e, { attrs: t }) {
		return () => K(e.tag, Y(t, { style: null }), { default: () => [G("svg", {
			class: "v-icon__svg",
			xmlns: "http://www.w3.org/2000/svg",
			viewBox: "0 0 24 24",
			role: "img",
			"aria-hidden": "true"
		}, [Array.isArray(e.icon) ? e.icon.map((e) => Array.isArray(e) ? G("path", {
			d: e[0],
			"fill-opacity": e[1]
		}, null) : G("path", { d: e }, null)) : G("path", { d: e.icon }, null)])] });
	}
});
qm({
	name: "VLigatureIcon",
	props: mh(),
	setup(e) {
		return () => K(e.tag, null, { default: () => [e.icon] });
	}
});
var _h = qm({
	name: "VClassIcon",
	props: mh(),
	setup(e) {
		return () => K(e.tag, { class: j(e.icon) }, null);
	}
}), vh = (e) => {
	let t = br(ph);
	if (!t) throw Error("Missing Vuetify Icons provide!");
	return { iconData: X(() => {
		let n = I(e);
		if (!n) return { component: hh };
		let r = n;
		if (/* @__PURE__ */ Bu(r) && (r = r.trim(), r.startsWith("$") && (r = t.aliases?.[r.slice(1)])), r || ku(`Could not find aliased icon "${n}"`), Array.isArray(r)) return {
			component: gh,
			icon: r
		};
		if (!/* @__PURE__ */ Bu(r)) return {
			component: hh,
			icon: r
		};
		let i = Object.keys(t.sets).find((e) => /* @__PURE__ */ Bu(r) && r.startsWith(`${e}:`)), a = i ? r.slice(i.length + 1) : r;
		return {
			component: t.sets[i ?? t.defaultSet].component,
			icon: a
		};
	}) };
}, yh = {
	collapse: "mdi-chevron-up",
	complete: "mdi-check",
	cancel: "mdi-close-circle",
	close: "mdi-close",
	delete: "mdi-close-circle",
	clear: "mdi-close-circle",
	success: "mdi-check-circle",
	info: "mdi-information",
	warning: "mdi-alert-circle",
	error: "mdi-close-circle",
	prev: "mdi-chevron-left",
	next: "mdi-chevron-right",
	checkboxOn: "mdi-checkbox-marked",
	checkboxOff: "mdi-checkbox-blank-outline",
	checkboxIndeterminate: "mdi-minus-box",
	delimiter: "mdi-circle",
	sortAsc: "mdi-arrow-up",
	sortDesc: "mdi-arrow-down",
	expand: "mdi-chevron-down",
	menu: "mdi-menu",
	subgroup: "mdi-menu-down",
	dropdown: "mdi-menu-down",
	radioOn: "mdi-radiobox-marked",
	radioOff: "mdi-radiobox-blank",
	edit: "mdi-pencil",
	ratingEmpty: "mdi-star-outline",
	ratingFull: "mdi-star",
	ratingHalf: "mdi-star-half-full",
	loading: "mdi-cached",
	first: "mdi-page-first",
	last: "mdi-page-last",
	unfold: "mdi-unfold-more-horizontal",
	file: "mdi-paperclip",
	plus: "mdi-plus",
	minus: "mdi-minus",
	calendar: "mdi-calendar",
	clock: "mdi-clock-outline",
	treeviewCollapse: "mdi-menu-down",
	treeviewExpand: "mdi-menu-right",
	tableGroupCollapse: "mdi-chevron-down",
	tableGroupExpand: "mdi-chevron-right",
	eyeDropper: "mdi-eyedropper",
	upload: "mdi-cloud-upload",
	color: "mdi-palette",
	command: "mdi-apple-keyboard-command",
	ctrl: "mdi-apple-keyboard-control",
	space: "mdi-keyboard-space",
	shift: "mdi-apple-keyboard-shift",
	alt: "mdi-apple-keyboard-option",
	enter: "mdi-keyboard-return",
	arrowup: "mdi-arrow-up",
	arrowdown: "mdi-arrow-down",
	arrowleft: "mdi-arrow-left",
	arrowright: "mdi-arrow-right",
	backspace: "mdi-backspace",
	play: "mdi-play",
	pause: "mdi-pause",
	fullscreen: "mdi-fullscreen",
	fullscreenExit: "mdi-fullscreen-exit",
	volumeHigh: "mdi-volume-high",
	volumeMedium: "mdi-volume-medium",
	volumeLow: "mdi-volume-low",
	volumeOff: "mdi-volume-variant-off",
	search: "mdi-magnify"
}, bh = { component: (e) => tc(_h, {
	...e,
	class: "mdi"
}) };
// node_modules/vuetify/lib/icons.js
function xh() {
	return {
		svg: { component: gh },
		class: { component: _h }
	};
}
function Sh(e) {
	let t = xh(), n = e?.defaultSet ?? "mdi";
	return n === "mdi" && !t.mdi && (t.mdi = bh), tp({
		defaultSet: n,
		sets: t,
		aliases: {
			...yh,
			vuetify: ["M8.2241 14.2009L12 21L22 3H14.4459L8.2241 14.2009Z", ["M7.26303 12.4733L7.00113 12L2 3H12.5261C12.5261 3 12.5261 3 12.5261 3L7.26303 12.4733Z", .6]],
			"vuetify-outline": "svg:M7.26 12.47 12.53 3H2L7.26 12.47ZM14.45 3 8.22 14.2 12 21 22 3H14.45ZM18.6 5 12 16.88 10.51 14.2 15.62 5ZM7.26 8.35 5.4 5H9.13L7.26 8.35Z",
			"vuetify-play": ["m6.376 13.184-4.11-7.192C1.505 4.66 2.467 3 4.003 3h8.532l-.953 1.576-.006.01-.396.677c-.429.732-.214 1.507.194 2.015.404.503 1.092.878 1.869.806a3.72 3.72 0 0 1 1.005.022c.276.053.434.143.523.237.138.146.38.635-.25 2.09-.893 1.63-1.553 1.722-1.847 1.677-.213-.033-.468-.158-.756-.406a4.95 4.95 0 0 1-.8-.927c-.39-.564-1.04-.84-1.66-.846-.625-.006-1.316.27-1.693.921l-.478.826-.911 1.506Z", ["M9.093 11.552c.046-.079.144-.15.32-.148a.53.53 0 0 1 .43.207c.285.414.636.847 1.046 1.2.405.35.914.662 1.516.754 1.334.205 2.502-.698 3.48-2.495l.014-.028.013-.03c.687-1.574.774-2.852-.005-3.675-.37-.391-.861-.586-1.333-.676a5.243 5.243 0 0 0-1.447-.044c-.173.016-.393-.073-.54-.257-.145-.18-.127-.316-.082-.392l.393-.672L14.287 3h5.71c1.536 0 2.499 1.659 1.737 2.992l-7.997 13.996c-.768 1.344-2.706 1.344-3.473 0l-3.037-5.314 1.377-2.278.004-.006.004-.007.481-.831Z", .6]]
		}
	}, e);
}
// node_modules/vuetify/lib/composables/toggleScope.js
function Ch(e, t) {
	let n;
	function r() {
		n = Ne(), n.run(() => t.length ? t(() => {
			n?.stop(), r();
		}) : t());
	}
	z(e, (e) => {
		e && !n ? r() : e || (n?.stop(), n = void 0);
	}, { immediate: !0 }), Fe(() => {
		n?.stop();
	});
}
// node_modules/vuetify/lib/composables/proxiedModel.js
function wh(e, t, n, r = (e) => e, i = (e) => e) {
	let a = Im("useProxiedModel"), o = /* @__PURE__ */ N(/* @__PURE__ */ Ju(e[t]) ? n : e[t]), s = rp(t), c = X(s === t ? () => (e[t], !!(a.vnode.props?.hasOwnProperty(t) && a.vnode.props?.hasOwnProperty(`onUpdate:${t}`))) : () => (e[t], !(!a.vnode.props?.hasOwnProperty(t) && !a.vnode.props?.hasOwnProperty(s) || !a.vnode.props?.hasOwnProperty(`onUpdate:${t}`) && !a.vnode.props?.hasOwnProperty(`onUpdate:${s}`))));
	Ch(() => !c.value, () => {
		z(() => e[t], (e) => {
			o.value = e;
		});
	});
	let l = X({
		get() {
			let n = e[t];
			return r(c.value ? n : o.value);
		},
		set(n) {
			let s = i(n), l = /* @__PURE__ */ sn(c.value ? e[t] : o.value);
			l !== s && r(l) !== n && (o.value = s, a?.emit(`update:${t}`, s));
		}
	});
	return Object.defineProperty(l, "externalValue", { get: () => c.value ? e[t] : o.value }), l;
}
// node_modules/vuetify/lib/locale/en.js
var Th = {
	badge: "Badge",
	open: "Open",
	close: "Close",
	dismiss: "Dismiss",
	confirmEdit: {
		ok: "OK",
		cancel: "Cancel"
	},
	dataIterator: {
		noResultsText: "No matching records found",
		loadingText: "Loading items..."
	},
	dataTable: {
		itemsPerPageText: "Rows per page:",
		ariaLabel: {
			sortDescending: "Sorted descending.",
			sortAscending: "Sorted ascending.",
			sortNone: "Not sorted.",
			activateNone: "Activate to remove sorting.",
			activateDescending: "Activate to sort descending.",
			activateAscending: "Activate to sort ascending.",
			selectRow: "Select row",
			selectAll: "Select all",
			selectGroup: "Select group"
		},
		sortBy: "Sort by"
	},
	dataFooter: {
		itemsPerPageText: "Items per page:",
		itemsPerPageAll: "All",
		nextPage: "Next page",
		prevPage: "Previous page",
		firstPage: "First page",
		lastPage: "Last page",
		pageText: "{0}-{1} of {2}"
	},
	dateRangeInput: { divider: "to" },
	monthPicker: {
		title: "Select month",
		itemsSelected: "{0} selected",
		header: "Enter month",
		range: { title: "Enter months" },
		ariaLabel: {
			previousYear: "Previous year",
			nextYear: "Next year",
			selectYear: "Select year",
			currentMonth: "Current month, {0}"
		}
	},
	datePicker: {
		itemsSelected: "{0} selected",
		range: {
			title: "Select dates",
			header: "Enter dates"
		},
		title: "Select date",
		header: "Enter date",
		input: { placeholder: "Enter date" },
		ariaLabel: {
			previousMonth: "Previous month",
			nextMonth: "Next month",
			selectYear: "Select year",
			previousYear: "Previous year",
			nextYear: "Next year",
			selectMonth: "Select month",
			selectDate: "{0}",
			currentDate: "Today, {0}"
		}
	},
	noDataText: "No data available",
	carousel: {
		prev: "Previous visual",
		next: "Next visual",
		ariaLabel: { delimiter: "Carousel slide {0} of {1}" }
	},
	calendar: {
		moreEvents: "{0} more",
		today: "Today"
	},
	heatmap: {
		less: "Less",
		more: "More"
	},
	input: {
		clear: "Clear {0}",
		prependAction: "{0} prepended action",
		appendAction: "{0} appended action",
		otp: "Enter verification code"
	},
	fileInput: {
		counter: "{0} files",
		counterSize: "{0} files ({1} in total)"
	},
	fileUpload: {
		title: "Drag and drop files here",
		divider: "or",
		browse: "Browse Files"
	},
	timePicker: {
		am: "AM",
		pm: "PM",
		title: "Select Time",
		hour: "Hour",
		minute: "Minute",
		second: "Second",
		notAllowed: "Value is not allowed"
	},
	pagination: { ariaLabel: {
		root: "Pagination Navigation",
		next: "Next page",
		previous: "Previous page",
		page: "Go to page {0}",
		currentPage: "Page {0}, Current page",
		first: "First page",
		last: "Last page"
	} },
	stepper: {
		next: "Next",
		prev: "Previous"
	},
	rating: { ariaLabel: { item: "Rating {0} of {1}" } },
	rangeSlider: { ariaLabel: {
		start: "Minimum",
		end: "Maximum"
	} },
	splitBtn: { menu: "More options" },
	loading: "Loading...",
	infiniteScroll: {
		loadMore: "Load more",
		empty: "No more"
	},
	rules: {
		required: "This field is required",
		email: "Please enter a valid email",
		number: "This field can only contain numbers",
		integer: "This field can only contain integer values",
		capital: "This field can only contain uppercase letters",
		maxLength: "You must enter a maximum of {0} characters",
		minLength: "You must enter a minimum of {0} characters",
		strictLength: "The length of the entered field is invalid",
		exclude: "The {0} character is not allowed",
		notEmpty: "Please choose at least one value",
		pattern: "Invalid format"
	},
	command: { search: "Type a command or search..." },
	hotkey: {
		then: "then",
		ctrl: "Ctrl",
		command: "Command",
		space: "Space",
		shift: "Shift",
		alt: "Alt",
		enter: "Enter",
		escape: "Escape",
		upArrow: "Up Arrow",
		downArrow: "Down Arrow",
		leftArrow: "Left Arrow",
		rightArrow: "Right Arrow",
		backspace: "Backspace",
		option: "Option",
		plus: "plus",
		shortcut: "Keyboard shortcut: {0}",
		or: "or"
	},
	media: {
		play: "Play",
		pause: "Pause",
		seek: "Seek",
		volume: "Volume",
		mute: "Mute",
		unmute: "Unmute",
		enterFullscreen: "Full screen",
		exitFullscreen: "Exit full screen"
	},
	colorPicker: { ariaLabel: {
		eyedropper: "Select color with eyedropper",
		hueSlider: "Hue",
		alphaSlider: "Alpha",
		redInput: "Red value",
		greenInput: "Green value",
		blueInput: "Blue value",
		alphaInput: "Alpha value",
		hueInput: "Hue value",
		saturationInput: "Saturation value",
		lightnessInput: "Lightness value",
		hexInput: "HEX value",
		hexaInput: "HEX with alpha value",
		changeFormat: "Change color format"
	} }
}, Eh = "$vuetify.", Dh = (e, t) => e.replace(/\{(\d+)\}/g, (e, n) => String(t[Number(n)]));
function Oh(e, t) {
	e.has(t) || e.register({ id: t }), e.selectedId.value !== t && e.select(t);
}
function kh(e, t, n) {
	let r = Yd({
		fallback: t,
		messages: n
	});
	return Oh(r, e), r;
}
var Ah = (e, t, n) => {
	let r = /* @__PURE__ */ P(kh(e.value, t.value, n.value));
	return z(e, (e) => Oh(r.value, e), { flush: "sync" }), z([t, n], () => {
		r.value = kh(e.value, t.value, n.value);
	}, {
		deep: !0,
		flush: "sync"
	}), (e, ...t) => {
		if (!e.startsWith(Eh)) return Dh(e, t);
		let n = r.value.ti(e.slice(9), ...t);
		return /* @__PURE__ */ Bu(n) ? n : (Au(`Translation key "${e}" not found in fallback`), e);
	};
};
function jh(e, t) {
	return (n, r) => new Intl.NumberFormat([e.value, t.value], r).format(n);
}
function Mh(e, t) {
	return jh(e, t)(.1).includes(",") ? "," : ".";
}
function Nh(e, t) {
	return new Intl.NumberFormat([e.value, t.value], { useGrouping: !0 }).formatToParts(1e4).find((e) => e.type === "group")?.value ?? "\xA0";
}
function Ph(e, t, n) {
	let r = wh(e, t, e[t] ?? n.value);
	return r.value = e[t] ?? n.value, z(n, (i) => {
		e[t] ?? (r.value = n.value);
	}), r;
}
function Fh(e) {
	return (t) => {
		let n = Ph(t, "locale", e.current), r = Ph(t, "fallback", e.fallback), i = Ph(t, "messages", e.messages);
		return {
			name: "vuetify",
			current: n,
			fallback: r,
			messages: i,
			decimalSeparator: /* @__PURE__ */ L(() => Mh(n, r)),
			numericGroupSeparator: /* @__PURE__ */ L(() => Nh(n, r)),
			t: Ah(n, r, i),
			n: jh(n, r),
			provide: Fh({
				current: n,
				fallback: r,
				messages: i
			})
		};
	};
}
function Ih(e) {
	let t = /* @__PURE__ */ P(e?.locale ?? "en"), n = /* @__PURE__ */ P(e?.fallback ?? "en"), r = /* @__PURE__ */ N({
		en: Th,
		...e?.messages
	});
	return {
		name: "vuetify",
		current: t,
		fallback: n,
		messages: r,
		decimalSeparator: /* @__PURE__ */ L(() => e?.decimalSeparator ?? Mh(t, n)),
		numericGroupSeparator: /* @__PURE__ */ L(() => e?.numericGroupSeparator ?? Nh(t, n)),
		t: Ah(t, n, r),
		n: jh(t, n),
		provide: Fh({
			current: t,
			fallback: n,
			messages: r
		})
	};
}
// node_modules/vuetify/lib/composables/locale.js
var Lh = Symbol.for("vuetify:locale");
function Rh(e) {
	let t = e?.adapter?.name ? e.adapter : Ih(e), n = Vh(t, e);
	return {
		...t,
		...n
	};
}
function zh() {
	let e = br(Lh);
	if (!e) throw Error("[Vuetify] Could not find injected locale instance");
	return e;
}
function Bh() {
	return {
		af: !1,
		ar: !0,
		bg: !1,
		ca: !1,
		ckb: !0,
		cs: !1,
		de: !1,
		el: !1,
		en: !1,
		es: !1,
		et: !1,
		fa: !0,
		fi: !1,
		fr: !1,
		hr: !1,
		hu: !1,
		he: !0,
		id: !1,
		it: !1,
		ja: !1,
		km: !1,
		ko: !1,
		lv: !1,
		lt: !1,
		nl: !1,
		no: !1,
		pl: !1,
		pt: !1,
		ro: !1,
		ru: !1,
		sk: !1,
		sl: !1,
		srCyrl: !1,
		srLatn: !1,
		sv: !1,
		th: !1,
		tr: !1,
		az: !1,
		uk: !1,
		vi: !1,
		zhHans: !1,
		zhHant: !1
	};
}
function Vh(e, t) {
	let n = /* @__PURE__ */ N(t?.rtl ?? Bh()), r = Sf();
	return z(() => n.value[e.current.value] ?? !1, (e) => {
		r.isRtl.value = e;
	}, {
		flush: "sync",
		immediate: !0
	}), {
		isRtl: /* @__PURE__ */ $t(r.isRtl),
		rtl: n,
		rtlClasses: /* @__PURE__ */ L(() => `v-locale--is-${r.isRtl.value ? "rtl" : "ltr"}`)
	};
}
function Hh() {
	let e = br(Lh);
	if (!e) throw Error("[Vuetify] Could not find injected rtl instance");
	return {
		isRtl: e.isRtl,
		rtlClasses: e.rtlClasses
	};
}
// node_modules/vuetify/lib/composables/date/adapters/vuetify.js
function Uh(e) {
	let t = e.slice(-2).toUpperCase();
	switch (!0) {
		case e === "GB-alt-variant": return {
			firstDay: 0,
			firstWeekSize: 4
		};
		case e === "001": return {
			firstDay: 1,
			firstWeekSize: 1
		};
		case "AG AS BD BR BS BT BW BZ CA CO DM DO ET GT GU HK HN ID IL IN JM JP KE\n    KH KR LA MH MM MO MT MX MZ NI NP PA PE PH PK PR PY SA SG SV TH TT TW UM US\n    VE VI WS YE ZA ZW".includes(t): return {
			firstDay: 0,
			firstWeekSize: 1
		};
		case "AI AL AM AR AU AZ BA BM BN BY CL CM CN CR CY EC GE HR KG KZ LB LK LV\n    MD ME MK MN MY NZ RO RS SI TJ TM TR UA UY UZ VN XK".includes(t): return {
			firstDay: 1,
			firstWeekSize: 1
		};
		case "AD AN AT AX BE BG CH CZ DE DK EE ES FI FJ FO FR GB GF GP GR HU IE IS\n    IT LI LT LU MC MQ NL NO PL RE RU SE SK SM VA".includes(t): return {
			firstDay: 1,
			firstWeekSize: 4
		};
		case "AE AF BH DJ DZ EG IQ IR JO KW LY OM QA SD SY".includes(t): return {
			firstDay: 6,
			firstWeekSize: 1
		};
		case t === "MV": return {
			firstDay: 5,
			firstWeekSize: 1
		};
		case t === "PT": return {
			firstDay: 0,
			firstWeekSize: 4
		};
		default: return null;
	}
}
function Wh(e, t, n) {
	let r = [], i = [], a = qh(e), o = Jh(e), s = n ?? Uh(t)?.firstDay ?? 0, c = (a.getDay() - s + 7) % 7, l = (o.getDay() - s + 7) % 7;
	for (let e = 0; e < c; e++) {
		let t = new Date(a);
		t.setDate(t.getDate() - (c - e)), i.push(t);
	}
	for (let t = 1; t <= o.getDate(); t++) {
		let n = new Date(e.getFullYear(), e.getMonth(), t);
		i.push(n), i.length === 7 && (r.push(i), i = []);
	}
	for (let e = 1; e < 7 - l; e++) {
		let t = new Date(o);
		t.setDate(t.getDate() + e), i.push(t);
	}
	return i.length > 0 && r.push(i), r;
}
function Gh(e, t, n) {
	let r = (n ?? Uh(t)?.firstDay ?? 0) % 7;
	[
		0,
		1,
		2,
		3,
		4,
		5,
		6
	].includes(r) || (ku("Invalid firstDayOfWeek, expected discrete number in range [0-6]"), r = 0);
	let i = new Date(e);
	for (; i.getDay() !== r;) i.setDate(i.getDate() - 1);
	return i;
}
function Kh(e, t) {
	let n = new Date(e), r = ((Uh(t)?.firstDay ?? 0) + 6) % 7;
	for (; n.getDay() !== r;) n.setDate(n.getDate() + 1);
	return n;
}
function qh(e) {
	return new Date(e.getFullYear(), e.getMonth(), 1);
}
function Jh(e) {
	return new Date(e.getFullYear(), e.getMonth() + 1, 0);
}
function Yh(e) {
	let t = e.split("-").map(Number);
	return new Date(t[0], t[1] - 1, t[2]);
}
var Xh = /^([12]\d{3}-([1-9]|0[1-9]|1[0-2])-([1-9]|0[1-9]|[12]\d|3[01]))$/;
function Zh(e) {
	if (e == null) return /* @__PURE__ */ new Date();
	if (e instanceof Date) return e;
	if (typeof e == "string") {
		let t;
		if (Xh.test(e)) return Yh(e);
		if (t = Date.parse(e), !isNaN(t)) return new Date(t);
	}
	return null;
}
var Qh = new Date(2e3, 0, 2);
function $h(e, t, n) {
	let r = t ?? Uh(e)?.firstDay ?? 0;
	return (/* @__PURE__ */ rd(7)).map((t) => {
		let i = new Date(Qh);
		return i.setDate(Qh.getDate() + r + t), new Intl.DateTimeFormat(e, { weekday: n ?? "narrow" }).format(i);
	});
}
function eg(e, t, n, r) {
	let i = Zh(e) ?? /* @__PURE__ */ new Date(), a = r?.[t];
	if (typeof a == "function") return a(i, t, n);
	let o = {};
	switch (t) {
		case "fullDate":
			o = {
				year: "numeric",
				month: "short",
				day: "numeric"
			};
			break;
		case "fullDateWithWeekday":
			o = {
				weekday: "long",
				year: "numeric",
				month: "long",
				day: "numeric"
			};
			break;
		case "normalDate": return `${i.getDate()} ${new Intl.DateTimeFormat(n, { month: "long" }).format(i)}`;
		case "normalDateWithWeekday":
			o = {
				weekday: "short",
				day: "numeric",
				month: "short"
			};
			break;
		case "shortDate":
			o = {
				month: "short",
				day: "numeric"
			};
			break;
		case "year":
			o = { year: "numeric" };
			break;
		case "month":
			o = { month: "long" };
			break;
		case "monthShort":
			o = { month: "short" };
			break;
		case "monthAndYear":
			o = {
				month: "long",
				year: "numeric"
			};
			break;
		case "monthAndDate":
			o = {
				month: "long",
				day: "numeric"
			};
			break;
		case "weekday":
			o = { weekday: "long" };
			break;
		case "weekdayShort":
			o = { weekday: "short" };
			break;
		case "dayOfMonth": return new Intl.NumberFormat(n).format(i.getDate());
		case "hours12h":
			o = {
				hour: "numeric",
				hour12: !0
			};
			break;
		case "hours24h":
			o = {
				hour: "numeric",
				hour12: !1
			};
			break;
		case "minutes":
			o = { minute: "numeric" };
			break;
		case "seconds":
			o = { second: "numeric" };
			break;
		case "fullTime":
			o = {
				hour: "numeric",
				minute: "numeric"
			};
			break;
		case "fullTime12h":
			o = {
				hour: "numeric",
				minute: "numeric",
				hour12: !0
			};
			break;
		case "fullTime24h":
			o = {
				hour: "numeric",
				minute: "numeric",
				hour12: !1
			};
			break;
		case "fullDateTime":
			o = {
				year: "numeric",
				month: "short",
				day: "numeric",
				hour: "numeric",
				minute: "numeric"
			};
			break;
		case "fullDateTime12h":
			o = {
				year: "numeric",
				month: "short",
				day: "numeric",
				hour: "numeric",
				minute: "numeric",
				hour12: !0
			};
			break;
		case "fullDateTime24h":
			o = {
				year: "numeric",
				month: "short",
				day: "numeric",
				hour: "numeric",
				minute: "numeric",
				hour12: !1
			};
			break;
		case "keyboardDate":
			o = {
				year: "numeric",
				month: "2-digit",
				day: "2-digit"
			};
			break;
		case "keyboardDateTime": return o = {
			year: "numeric",
			month: "2-digit",
			day: "2-digit",
			hour: "numeric",
			minute: "numeric"
		}, new Intl.DateTimeFormat(n, o).format(i).replace(/, /g, " ");
		case "keyboardDateTime12h": return o = {
			year: "numeric",
			month: "2-digit",
			day: "2-digit",
			hour: "numeric",
			minute: "numeric",
			hour12: !0
		}, new Intl.DateTimeFormat(n, o).format(i).replace(/, /g, " ");
		case "keyboardDateTime24h": return o = {
			year: "numeric",
			month: "2-digit",
			day: "2-digit",
			hour: "numeric",
			minute: "numeric",
			hour12: !1
		}, new Intl.DateTimeFormat(n, o).format(i).replace(/, /g, " ");
		default: o = a ?? {
			timeZone: "UTC",
			timeZoneName: "short"
		};
	}
	return new Intl.DateTimeFormat(n, o).format(i);
}
function tg(e, t) {
	let n = e.toJsDate(t);
	return `${n.getFullYear()}-${$f(String(n.getMonth() + 1), 2, "0")}-${$f(String(n.getDate()), 2, "0")}`;
}
function ng(e) {
	let [t, n, r] = e.split("-").map(Number);
	return new Date(t, n - 1, r);
}
function rg(e, t) {
	let n = new Date(e);
	return n.setMinutes(n.getMinutes() + t), n;
}
function ig(e, t) {
	let n = new Date(e);
	return n.setHours(n.getHours() + t), n;
}
function ag(e, t) {
	let n = new Date(e);
	return n.setDate(n.getDate() + t), n;
}
function og(e, t) {
	let n = new Date(e);
	return n.setDate(n.getDate() + t * 7), n;
}
function sg(e, t) {
	let n = new Date(e);
	return n.setDate(1), n.setMonth(n.getMonth() + t), n;
}
function cg(e) {
	return e.getFullYear();
}
function lg(e) {
	return e.getMonth();
}
function ug(e, t, n, r) {
	let i = Uh(t), a = n ?? i?.firstDay ?? 0, o = i?.firstWeekSize ?? 1;
	return r === void 0 ? fg(e, t, a, o) : dg(e, t, a, r);
}
function dg(e, t, n, r) {
	let i = (7 + r - n) % 7, a = Gh(e, t, n), o = ag(a, 6);
	function s(e) {
		return (7 + new Date(e, 0, 1).getDay() - n) % 7;
	}
	let c = cg(a);
	c < cg(o) && s(c + 1) <= i && c++;
	let l = new Date(c, 0, 1), u = s(c), d = u <= i ? ag(l, -u) : ag(l, 7 - u);
	return 1 + kg(Ig(a), Fg(d), "weeks");
}
function fg(e, t, n, r) {
	let i = Gh(e, t, n), a = ag(Gh(e, t, n), 6);
	function o(e) {
		let r = new Date(e, 0, 1);
		return 7 - kg(r, Gh(r, t, n), "days");
	}
	let s = cg(i);
	s < cg(a) && o(s + 1) >= r && s++;
	let c = new Date(s, 0, 1), l = o(s), u = l >= r ? ag(c, l - 7) : ag(c, l);
	return 1 + kg(Ig(i), Fg(u), "weeks");
}
function pg(e) {
	return e.getDate();
}
function mg(e) {
	return new Date(e.getFullYear(), e.getMonth() + 1, 1);
}
function hg(e) {
	return new Date(e.getFullYear(), e.getMonth() - 1, 1);
}
function gg(e) {
	return e.getHours();
}
function _g(e) {
	return e.getMinutes();
}
function vg(e) {
	return new Date(e.getFullYear(), 0, 1);
}
function yg(e) {
	return new Date(e.getFullYear(), 11, 31);
}
function bg(e, t) {
	return Tg(e, t[0]) || Tg(e, t[1]) || Sg(e, t[0]) && wg(e, t[1]);
}
function xg(e) {
	let t = new Date(e);
	return t instanceof Date && !isNaN(t.getTime());
}
function Sg(e, t) {
	return e.getTime() > t.getTime();
}
function Cg(e, t) {
	return Sg(Fg(e), Fg(t));
}
function wg(e, t) {
	return e.getTime() < t.getTime();
}
function Tg(e, t) {
	return e.getTime() === t.getTime();
}
function Eg(e, t) {
	return e.getDate() === t.getDate() && e.getMonth() === t.getMonth() && e.getFullYear() === t.getFullYear();
}
function Dg(e, t) {
	return e.getMonth() === t.getMonth() && e.getFullYear() === t.getFullYear();
}
function Og(e, t) {
	return e.getFullYear() === t.getFullYear();
}
function kg(e, t, n) {
	let r = new Date(e), i = new Date(t);
	switch (n) {
		case "years": return r.getFullYear() - i.getFullYear();
		case "quarters": return Math.floor((r.getMonth() - i.getMonth() + (r.getFullYear() - i.getFullYear()) * 12) / 4);
		case "months": return r.getMonth() - i.getMonth() + (r.getFullYear() - i.getFullYear()) * 12;
		case "weeks": return Math.floor((r.getTime() - i.getTime()) / 6048e5);
		case "days": return Math.floor((r.getTime() - i.getTime()) / 864e5);
		case "hours": return Math.floor((r.getTime() - i.getTime()) / 36e5);
		case "minutes": return Math.floor((r.getTime() - i.getTime()) / 6e4);
		case "seconds": return Math.floor((r.getTime() - i.getTime()) / 1e3);
		default: return r.getTime() - i.getTime();
	}
}
function Ag(e, t) {
	let n = new Date(e);
	return n.setHours(t), n;
}
function jg(e, t) {
	let n = new Date(e);
	return n.setMinutes(t), n;
}
function Mg(e, t) {
	let n = new Date(e);
	return n.setMonth(t), n;
}
function Ng(e, t) {
	let n = new Date(e);
	return n.setDate(t), n;
}
function Pg(e, t) {
	let n = new Date(e);
	return n.setFullYear(t), n;
}
function Fg(e) {
	return new Date(e.getFullYear(), e.getMonth(), e.getDate(), 0, 0, 0, 0);
}
function Ig(e) {
	return new Date(e.getFullYear(), e.getMonth(), e.getDate(), 23, 59, 59, 999);
}
var Lg = class {
	constructor(e) {
		this.locale = e.locale, this.formats = e.formats;
	}
	date(e) {
		return Zh(e);
	}
	toJsDate(e) {
		return e;
	}
	toISO(e) {
		return tg(this, e);
	}
	parseISO(e) {
		return ng(e);
	}
	addMinutes(e, t) {
		return rg(e, t);
	}
	addHours(e, t) {
		return ig(e, t);
	}
	addDays(e, t) {
		return ag(e, t);
	}
	addWeeks(e, t) {
		return og(e, t);
	}
	addMonths(e, t) {
		return sg(e, t);
	}
	getWeekArray(e, t) {
		let n = t === void 0 ? void 0 : Number(t);
		return Wh(e, this.locale, n);
	}
	startOfWeek(e, t) {
		let n = t === void 0 ? void 0 : Number(t);
		return Gh(e, this.locale, n);
	}
	endOfWeek(e) {
		return Kh(e, this.locale);
	}
	startOfMonth(e) {
		return qh(e);
	}
	endOfMonth(e) {
		return Jh(e);
	}
	format(e, t) {
		return eg(e, t, this.locale, this.formats);
	}
	isEqual(e, t) {
		return Tg(e, t);
	}
	isValid(e) {
		return xg(e);
	}
	isWithinRange(e, t) {
		return bg(e, t);
	}
	isAfter(e, t) {
		return Sg(e, t);
	}
	isAfterDay(e, t) {
		return Cg(e, t);
	}
	isBefore(e, t) {
		return !Sg(e, t) && !Tg(e, t);
	}
	isSameDay(e, t) {
		return Eg(e, t);
	}
	isSameMonth(e, t) {
		return Dg(e, t);
	}
	isSameYear(e, t) {
		return Og(e, t);
	}
	setMinutes(e, t) {
		return jg(e, t);
	}
	setHours(e, t) {
		return Ag(e, t);
	}
	setMonth(e, t) {
		return Mg(e, t);
	}
	setDate(e, t) {
		return Ng(e, t);
	}
	setYear(e, t) {
		return Pg(e, t);
	}
	getDiff(e, t, n) {
		return kg(e, t, n);
	}
	getWeekdays(e, t) {
		let n = e === void 0 ? void 0 : Number(e);
		return $h(this.locale, n, t);
	}
	getYear(e) {
		return cg(e);
	}
	getMonth(e) {
		return lg(e);
	}
	getWeek(e, t, n) {
		let r = t === void 0 ? void 0 : Number(t), i = n === void 0 ? void 0 : Number(n);
		return ug(e, this.locale, r, i);
	}
	getDate(e) {
		return pg(e);
	}
	getNextMonth(e) {
		return mg(e);
	}
	getPreviousMonth(e) {
		return hg(e);
	}
	getHours(e) {
		return gg(e);
	}
	getMinutes(e) {
		return _g(e);
	}
	startOfDay(e) {
		return Fg(e);
	}
	endOfDay(e) {
		return Ig(e);
	}
	startOfYear(e) {
		return vg(e);
	}
	endOfYear(e) {
		return yg(e);
	}
}, Rg = Symbol.for("vuetify:date-options"), zg = Symbol.for("vuetify:date-adapter");
function Bg(e, t) {
	let n = tp({
		adapter: Lg,
		locale: {
			af: "af-ZA",
			ar: "ar-DZ",
			bg: "bg-BG",
			ca: "ca-ES",
			ckb: "ckb-IQ",
			cs: "cs-CZ",
			da: "da-DK",
			de: "de-DE",
			el: "el-GR",
			en: "en-US",
			et: "et-EE",
			fa: "fa-IR",
			fi: "fi-FI",
			hr: "hr-HR",
			hu: "hu-HU",
			he: "he-IL",
			id: "id-ID",
			it: "it-IT",
			ja: "ja-JP",
			km: "km-KH",
			ko: "ko-KR",
			lv: "lv-LV",
			lt: "lt-LT",
			nl: "nl-NL",
			no: "no-NO",
			pl: "pl-PL",
			pt: "pt-PT",
			ro: "ro-RO",
			ru: "ru-RU",
			sk: "sk-SK",
			sl: "sl-SI",
			srCyrl: "sr-Cyrl-RS",
			srLatn: "sr-Latn-RS",
			sv: "sv-SE",
			th: "th-TH",
			tr: "tr-TR",
			az: "az-AZ",
			uk: "uk-UA",
			vi: "vi-VN",
			zhHans: "zh-CN",
			zhHant: "zh-TW"
		}
	}, e);
	return {
		options: n,
		instance: Vg(n, t)
	};
}
function Vg(e, t) {
	let n = /* @__PURE__ */ Zt(/* @__PURE__ */ zu(e.adapter) ? new e.adapter({
		locale: e.locale[t.current.value] ?? t.current.value,
		formats: e.formats
	}) : e.adapter);
	return z(t.current, (t) => {
		n.locale = e.locale[t] ?? t ?? n.locale;
	}), n;
}
// node_modules/vuetify/lib/composables/display.js
var Hg = Symbol.for("vuetify:display"), Ug = {
	mobileBreakpoint: "lg",
	thresholds: {
		xs: 0,
		sm: 600,
		md: 840,
		lg: 1145,
		xl: 1545,
		xxl: 2138
	}
}, Wg = (e = Ug) => tp(Ug, e);
function Gg(e) {
	let t = Cf && !e ? window.navigator.userAgent : "ssr";
	function n(e) {
		return !!t.match(e);
	}
	return {
		android: n(/android/i),
		ios: n(/iphone|ipad|ipod/i),
		cordova: n(/cordova/i),
		electron: n(/electron/i),
		chrome: n(/chrome/i),
		edge: n(/edge/i),
		firefox: n(/firefox/i),
		opera: n(/opera/i),
		win: n(/win/i),
		mac: n(/mac/i),
		linux: n(/linux/i),
		touch: Tf,
		ssr: t === "ssr"
	};
}
function Kg(e, t) {
	let { thresholds: n, mobileBreakpoint: r } = Wg(e), i = /* @__PURE__ */ Uu(t) ? t : t ? {
		clientWidth: 0,
		clientHeight: 0
	} : void 0, a = yf({
		breakpoints: n,
		mobileBreakpoint: r,
		ssr: i
	}), o = /* @__PURE__ */ P(Gg(t)), s = i ? Ne() : void 0;
	function c() {
		s ? s.run(() => a.update()) : a.update(), o.value = Gg();
	}
	return {
		xs: a.xs,
		sm: a.sm,
		md: a.md,
		lg: a.lg,
		xl: a.xl,
		xxl: a.xxl,
		smAndUp: a.smAndUp,
		mdAndUp: a.mdAndUp,
		lgAndUp: a.lgAndUp,
		xlAndUp: a.xlAndUp,
		smAndDown: a.smAndDown,
		mdAndDown: a.mdAndDown,
		lgAndDown: a.lgAndDown,
		xlAndDown: a.xlAndDown,
		name: a.name,
		height: a.height,
		width: a.width,
		mobile: a.isMobile,
		mobileBreakpoint: /* @__PURE__ */ P(r),
		platform: o,
		thresholds: /* @__PURE__ */ P(n),
		ssr: !!t,
		update: c
	};
}
var qg = Q({
	mobile: {
		type: Boolean,
		default: !1
	},
	mobileBreakpoint: [Number, String]
}, "display");
function Jg(e = { mobile: null }, t = Lm()) {
	let n = br(Hg);
	if (!n) throw Error("Could not find Vuetify display injection");
	function r(e, t, n) {
		return n ? !window.matchMedia(`(min-width: ${e}px)`).matches : t < e;
	}
	let i = X(() => {
		let t = n.width.value, i = Ef && !n.platform.value.ssr;
		return e.mobile ? !0 : /* @__PURE__ */ Vu(e.mobileBreakpoint) ? r(e.mobileBreakpoint, t, i) : e.mobileBreakpoint ? r(n.thresholds.value[e.mobileBreakpoint], t, i) : /* @__PURE__ */ Ku(e.mobile) ? n.mobile.value : !1;
	}), a = /* @__PURE__ */ L(() => t ? { [`${t}--mobile`]: i.value } : {});
	return {
		...n,
		displayClasses: a,
		mobile: i
	};
}
// node_modules/vuetify/lib/composables/goto.js
var Yg = Symbol.for("vuetify:goto");
function Xg() {
	return {
		container: void 0,
		duration: 300,
		layout: !1,
		offset: 0,
		easing: "easeInOutCubic",
		patterns: rh
	};
}
function Zg(e) {
	return Qg(e) ?? (document.scrollingElement || document.body);
}
function Qg(e) {
	return /* @__PURE__ */ Bu(e) ? document.querySelector(e) : If(e);
}
function $g(e, t, n) {
	if (/* @__PURE__ */ Vu(e)) return t && n ? -e : e;
	let r = Qg(e), i = 0;
	for (; r;) i += t ? r.offsetLeft : r.offsetTop, r = r.offsetParent;
	return i;
}
function e_(e, t) {
	return {
		rtl: t.isRtl,
		options: tp(Xg(), e)
	};
}
async function t_(e, t, n, r) {
	let i = n ? "scrollLeft" : "scrollTop", a = tp(r?.options ?? Xg(), t), o = r?.rtl.value, s = (/* @__PURE__ */ Vu(e) ? e : Qg(e)) ?? 0, c = a.container === "parent" && s instanceof HTMLElement ? s.parentElement : Zg(a.container), l = Df() ? a.patterns.instant : /* @__PURE__ */ zu(a.easing) ? a.easing : a.patterns[a.easing];
	if (!l) throw TypeError(`Easing function "${a.easing}" not found.`);
	let u;
	if (/* @__PURE__ */ Vu(s)) u = $g(s, n, o);
	else if (u = $g(s, n, o) - $g(c, n, o), a.layout) {
		let e = window.getComputedStyle(s).getPropertyValue("--v-layout-top");
		e && (u -= parseInt(e, 10));
	}
	u += a.offset, u = r_(c, u, !!o, !!n);
	let d = c[i] ?? 0;
	if (u === d) return Promise.resolve(u);
	let f = performance.now();
	return new Promise((e) => requestAnimationFrame(function t(n) {
		let r = (n - f) / a.duration, o = Math.floor(d + (u - d) * l(Yf(r, 0, 1)));
		if (c[i] = o, r >= 1 && Math.abs(o - c[i]) < 10) return e(u);
		if (r > 2) return ku("Scroll target is not reachable"), e(c[i]);
		requestAnimationFrame(t);
	}));
}
function n_(e = {}) {
	let t = br(Yg), { isRtl: n } = Hh();
	if (!t) throw Error("[Vuetify] Could not find injected goto instance");
	let r = {
		...t,
		rtl: /* @__PURE__ */ L(() => t.rtl.value || n.value)
	};
	async function i(t, n) {
		return t_(t, tp(e, n), !1, r);
	}
	return i.horizontal = async (t, n) => t_(t, tp(e, n), !0, r), i;
}
function r_(e, t, n, r) {
	let { scrollWidth: i, scrollHeight: a } = e, [o, s] = e === document.scrollingElement ? [window.innerWidth, window.innerHeight] : [e.offsetWidth, e.offsetHeight], c, l;
	return r ? n ? (c = -(i - o), l = 0) : (c = 0, l = i - o) : (c = 0, l = a + -s), Yf(t, c, l);
}
// node_modules/vuetify/lib/composables/theme.js
var i_ = Symbol.for("vuetify:theme"), a_ = Q({ theme: String }, "theme");
function o_() {
	return {
		defaultTheme: "system",
		prefix: "v-",
		variations: {
			colors: [],
			lighten: 0,
			darken: 0
		},
		themes: {
			light: {
				dark: !1,
				colors: {
					background: "#FFFFFF",
					surface: "#FFFFFF",
					"surface-bright": "#FFFFFF",
					"surface-light": "#EEEEEE",
					"surface-variant": "#424242",
					"on-surface-variant": "#EEEEEE",
					primary: "#1867C0",
					"primary-darken-1": "#1F5592",
					secondary: "#48A9A6",
					"secondary-darken-1": "#018786",
					error: "#B00020",
					info: "#2196F3",
					success: "#4CAF50",
					warning: "#FB8C00"
				},
				variables: {
					"border-color": "#000000",
					"border-opacity": .12,
					"shadow-color": "#000000",
					"high-emphasis-opacity": .87,
					"medium-emphasis-opacity": .6,
					"disabled-opacity": .38,
					"idle-opacity": .04,
					"hover-opacity": .04,
					"focus-opacity": .12,
					"selected-opacity": .08,
					"activated-opacity": .12,
					"pressed-opacity": .12,
					"dragged-opacity": .08,
					"theme-kbd": "#EEEEEE",
					"theme-on-kbd": "#000000",
					"theme-code": "#F5F5F5",
					"theme-on-code": "#000000",
					"theme-on-dark": "#FFF",
					"theme-on-light": "#000",
					"elevation-overlay-color": "black",
					"elevation-overlay-opacity-step": "2%",
					"highlight-opacity": "8%"
				}
			},
			dark: {
				dark: !0,
				colors: {
					background: "#121212",
					surface: "#212121",
					"surface-bright": "#ccbfd6",
					"surface-light": "#424242",
					"surface-variant": "#c8c8c8",
					"on-surface-variant": "#000000",
					primary: "#2196F3",
					"primary-darken-1": "#277CC1",
					secondary: "#54B6B2",
					"secondary-darken-1": "#48A9A6",
					error: "#CF6679",
					info: "#2196F3",
					success: "#4CAF50",
					warning: "#FB8C00"
				},
				variables: {
					"border-color": "#FFFFFF",
					"border-opacity": .12,
					"shadow-color": "#000000",
					"high-emphasis-opacity": 1,
					"medium-emphasis-opacity": .7,
					"disabled-opacity": .5,
					"idle-opacity": .1,
					"hover-opacity": .04,
					"focus-opacity": .12,
					"selected-opacity": .08,
					"activated-opacity": .12,
					"pressed-opacity": .16,
					"dragged-opacity": .08,
					"theme-kbd": "#424242",
					"theme-on-kbd": "#FFFFFF",
					"theme-code": "#343434",
					"theme-on-code": "#CCCCCC",
					"theme-on-dark": "#FFF",
					"theme-on-light": "#000",
					"elevation-overlay-color": "white",
					"elevation-overlay-opacity-step": "2%",
					"highlight-opacity": "20%"
				}
			}
		},
		stylesheetId: "vuetify-theme-stylesheet",
		scoped: !1,
		utilities: !0,
		transition: !1
	};
}
function s_(e = o_()) {
	let t = o_();
	return e ? tp(t, e) : {
		...t,
		isDisabled: !0
	};
}
function c_(e, t, n, r) {
	e.push(`${p_(t, r)} {\n`, ...n.map((e) => `  ${e};\n`), "}\n");
}
function l_(e, t) {
	let n = e.dark ? 2 : 1, r = e.dark ? 1 : 2, i = [];
	for (let [a, o] of Object.entries(e.colors)) {
		let e = Cm(o);
		i.push(`--${t}theme-${a}: ${e.r},${e.g},${e.b}` + (/* @__PURE__ */ Vu(e.a) ? `,${e.a}` : "")), a.startsWith("on-") || i.push(`--${t}theme-${a}-overlay-multiplier: ${Nm(o) > .18 ? n : r}`);
	}
	for (let [n, r] of Object.entries(e.variables)) {
		let e = /* @__PURE__ */ Bu(r) && r.startsWith("#") ? Cm(r) : void 0, a = e ? `${e.r}, ${e.g}, ${e.b}` + (/* @__PURE__ */ Vu(e.a) ? `, ${e.a}` : "") : void 0;
		i.push(`--${t}${n}: ${a ?? r}`);
	}
	return i;
}
function u_(e, t, n) {
	let r = {};
	if (n) for (let i of ["lighten", "darken"]) {
		let a = i === "lighten" ? jm : Mm;
		for (let o of /* @__PURE__ */ rd(n[i], 1)) r[`${e}-${i}-${o}`] = Om(a(Cm(t), o));
	}
	return r;
}
function d_(e, t) {
	if (!t) return {};
	let n = {};
	for (let r of t.colors) {
		let i = e[r];
		i && (n = {
			...n,
			...u_(r, i, t)
		});
	}
	return n;
}
function f_(e, t) {
	let n = {};
	for (let r of Object.keys(e)) {
		if (r.startsWith("on-") || e[`on-${r}`]) continue;
		let i = `on-${r}`;
		n[i] = Pm(Cm(e[r])) ? t["theme-on-dark"] : t["theme-on-light"];
	}
	return n;
}
function p_(e, t) {
	if (!t) return e;
	let n = `:where(${t})`;
	return e === ":root" ? n : `${n} ${e}`;
}
function m_(e, t, n) {
	let r = h_(e, t);
	r && (r.innerHTML = n);
}
function h_(e, t) {
	if (!Cf) return null;
	let n = document.getElementById(e);
	return n || (n = document.createElement("style"), n.id = e, n.type = "text/css", t && n.setAttribute("nonce", t), document.head.appendChild(n)), n;
}
function g_(e) {
	let t = s_(e), n = /* @__PURE__ */ P(t.defaultTheme), r = /* @__PURE__ */ N(t.themes), i = /* @__PURE__ */ P("light"), a = X({
		get() {
			return n.value === "system" ? i.value : n.value;
		},
		set(e) {
			n.value = e;
		}
	}), o = X(() => {
		let e = {};
		for (let [n, i] of Object.entries(r.value)) {
			let a = tp(i.dark || n === "dark" ? r.value.dark : r.value.light, i), o = {
				...a.colors,
				...d_(a.colors, t.variations)
			};
			e[n] = {
				...a,
				colors: {
					...o,
					...f_(o, a.variables)
				}
			};
		}
		return e;
	}), s = /* @__PURE__ */ L(() => o.value[a.value]), c = /* @__PURE__ */ L(() => n.value === "system"), l = X(() => {
		let e = [], n = t.scoped ? t.prefix : "";
		e.push("@layer theme-base {\n"), c_(e, ":root", [`color-scheme: ${s.value?.dark ? "dark" : "light"}`], t.scope), c_(e, ":root", l_(s.value, t.prefix), t.scope);
		for (let [n, r] of Object.entries(o.value)) c_(e, `.${t.prefix}theme--${n}`, [`color-scheme: ${r.dark ? "dark" : "light"}`, ...l_(r, t.prefix)], t.scope);
		if (e.push("}\n"), t.utilities) {
			let r = [], i = [], a = new Set(Object.values(o.value).flatMap((e) => Object.keys(e.colors)));
			for (let e of a) e.startsWith("on-") ? c_(i, `.${e}`, [`color: rgb(var(--${t.prefix}theme-${e}))`], t.scope) : (c_(r, `.${n}bg-${e}`, [
				`--${t.prefix}theme-overlay-multiplier: var(--${t.prefix}theme-${e}-overlay-multiplier)`,
				`background-color: rgb(var(--${t.prefix}theme-${e}))`,
				`color: rgb(var(--${t.prefix}theme-on-${e}))`
			], t.scope), c_(i, `.${n}text-${e}`, [`color: rgb(var(--${t.prefix}theme-${e}))`], t.scope), c_(i, `.${n}border-${e}`, [`--${t.prefix}border-color: var(--${t.prefix}theme-${e})`], t.scope));
			e.push("@layer theme-background {\n", ...r.map((e) => `  ${e}`), "}\n", "@layer theme-foreground {\n", ...i.map((e) => `  ${e}`), "}\n");
		}
		return "@layer vuetify-utilities {\n" + e.map((e) => `  ${e}`).join("") + "\n}";
	}), u = /* @__PURE__ */ L(() => t.isDisabled ? void 0 : `${t.prefix}theme--${a.value}`), d = /* @__PURE__ */ L(() => Object.keys(o.value));
	if (Ef) {
		let e = window.matchMedia("(prefers-color-scheme: dark)");
		function t() {
			i.value = e.matches ? "dark" : "light";
		}
		t(), e.addEventListener("change", t, { passive: !0 }), Pe() && Fe(() => {
			e.removeEventListener("change", t);
		});
	}
	function f(e) {
		if (t.isDisabled) return;
		let n = e._context.provides.usehead;
		if (n) {
			function e() {
				return { style: [{
					textContent: l.value,
					id: t.stylesheetId,
					nonce: t.cspNonce || !1,
					tagPosition: "bodyOpen"
				}] };
			}
			if (n.push) {
				let t = n.push(e);
				Cf && z(l, () => {
					t.patch(e);
				});
			} else Cf ? (n.addHeadObjs(/* @__PURE__ */ L(e)), wr(() => n.updateDOM())) : n.addHeadObjs(e());
		} else {
			Cf ? z(l, e, { immediate: !0 }) : e();
			function e() {
				m_(t.stylesheetId, t.cspNonce, l.value);
			}
		}
	}
	let p;
	function m(e) {
		if (!e) {
			p = null;
			return;
		}
		let t, n;
		if (/* @__PURE__ */ Gu(e)) {
			let r = new Fp(e);
			t = r.left + r.width / 2, n = r.top + r.height / 2;
		} else t = e.clientX, n = e.clientY;
		let r = Math.min(98.9, 100 * t / window.innerWidth), i = 100 * n / window.innerHeight;
		p = `${r.toFixed(2)}% ${i.toFixed(2)}%`;
	}
	function h(e) {
		if (!(e ?? t.transition) && !p) return !1;
		let n = /* @__PURE__ */ Uu(t.transition) ? t.transition : {}, r = /* @__PURE__ */ Uu(e) ? e : {};
		return {
			origin: r.origin ?? p ?? n.origin,
			duration: r.duration ?? n.duration
		};
	}
	function g(e, t) {
		if (!Cf || !document.startViewTransition || Df()) return e(), Promise.resolve();
		let n = t.origin ?? "50% 0%", r = t.duration ?? "500ms", i = document.createElement("style");
		i.textContent = `html:active-view-transition-type(vuetify-theme)::view-transition-old(root) { animation: none; }html:active-view-transition-type(vuetify-theme)::view-transition-new(root) { animation: v-circle-in ${r} ease-in-out; }@keyframes v-circle-in {  from { clip-path: circle(0% at ${n}); }  to { clip-path: circle(150% at ${n}); }}`, document.head.appendChild(i);
		let a = document.startViewTransition({
			update: () => e(),
			types: ["vuetify-theme"]
		});
		return a.finished.then(() => {
			p = null, i.remove();
		}), a.updateCallbackDone;
	}
	function _(e, t) {
		if (e !== "system" && !d.value.includes(e)) return ku(`Theme "${e}" not found on the Vuetify theme instance`), Promise.resolve();
		let n = () => {
			a.value = e;
		}, r = h(t);
		return r ? g(n, r) : (n(), Promise.resolve());
	}
	function v(e = d.value, t) {
		let n = e.indexOf(a.value);
		return _(e[n === -1 ? 0 : (n + 1) % e.length], t);
	}
	function y(e = ["light", "dark"], t) {
		return v(e, t);
	}
	let b = new Proxy(a, {
		get(e, t) {
			return Reflect.get(e, t);
		},
		set(e, t, n) {
			return t === "value" && ju(`theme.global.name.value = ${n}`, `theme.change('${n}')`), Reflect.set(e, t, n);
		}
	});
	return {
		install: f,
		change: _,
		cycle: v,
		toggle: y,
		setTransitionOrigin: m,
		isDisabled: t.isDisabled,
		isSystem: c,
		name: a,
		themes: r,
		current: s,
		computedThemes: o,
		prefix: t.prefix,
		themeClasses: u,
		styles: l,
		global: {
			name: b,
			current: s
		}
	};
}
function __(e) {
	Im("provideTheme");
	let t = br(i_, null);
	if (!t) throw Error("Could not find Vuetify theme injection");
	let n = /* @__PURE__ */ L(() => e.theme ?? t.name.value), r = /* @__PURE__ */ L(() => t.computedThemes.value[n.value]), i = /* @__PURE__ */ L(() => t.isDisabled ? void 0 : `${t.prefix}theme--${n.value}`), a = {
		...t,
		name: n,
		current: r,
		themeClasses: i
	};
	return yr(i_, a), a;
}
function v_() {
	Im("useTheme");
	let e = br(i_, null);
	if (!e) throw Error("Could not find Vuetify theme injection");
	return e;
}
// node_modules/vuetify/lib/composables/layout.js
var y_ = Symbol.for("vuetify:layout"), b_ = Symbol.for("vuetify:layout-item"), x_ = 1e3, S_ = Q({
	overlaps: {
		type: Array,
		default: () => []
	},
	fullHeight: Boolean
}, "layout"), C_ = Q({
	name: { type: String },
	order: {
		type: [Number, String],
		default: 0
	},
	absolute: Boolean
}, "layout-item");
function w_() {
	let e = br(y_);
	if (!e) throw Error("[Vuetify] Could not find injected layout");
	return {
		getLayoutItem: e.getLayoutItem,
		mainRect: e.mainRect,
		mainStyles: e.mainStyles,
		layoutRect: e.layoutRect
	};
}
function T_(e) {
	let t = br(y_);
	if (!t) throw Error("[Vuetify] Could not find injected layout");
	let n = e.id ?? `layout-item-${oi()}`, r = Im("useLayoutItem");
	yr(b_, { id: n });
	let i = /* @__PURE__ */ P(!1);
	Wi(() => i.value = !0), Ui(() => i.value = !1);
	let { layoutItemStyles: a, layoutItemScrimStyles: o } = t.register(r, {
		...e,
		active: X(() => !i.value && e.active.value),
		id: n
	});
	return ta(() => t.unregister(n)), {
		layoutItemStyles: a,
		layoutRect: t.layoutRect,
		layoutItemScrimStyles: o
	};
}
var E_ = (e, t, n, r, i, a) => {
	let o = {
		top: 0,
		left: 0,
		right: 0,
		bottom: 0
	}, s = { ...o }, c = [{
		id: "",
		layer: { ...o },
		percent: { ...s }
	}];
	for (let l of e) {
		let e = t.get(l), u = n.get(l), d = r.get(l);
		if (!e || !u || !d) continue;
		let f = {
			...o,
			[e.value]: o[e.value] + (d.value ? i(u.value, e.value) : 0)
		}, p = {
			...s,
			[e.value]: s[e.value] + (d.value ? a(u.value) : 0)
		};
		c.push({
			id: l,
			layer: f,
			percent: p
		}), o = f, s = p;
	}
	return c;
};
function D_(e) {
	let t = br(y_, null), n = X(() => t ? t.rootZIndex.value - 100 : x_), r = /* @__PURE__ */ N([]), i = /* @__PURE__ */ Zt(/* @__PURE__ */ new Map()), a = /* @__PURE__ */ Zt(/* @__PURE__ */ new Map()), o = /* @__PURE__ */ Zt(/* @__PURE__ */ new Map()), s = /* @__PURE__ */ Zt(/* @__PURE__ */ new Map()), c = /* @__PURE__ */ Zt(/* @__PURE__ */ new Map()), l = Sp(), u = /* @__PURE__ */ P();
	cf(() => l.el, (e) => {
		let { left: t, top: n, width: r, height: i } = e[0].contentRect;
		u.value = new Fp({
			x: t,
			y: n,
			width: r,
			height: i
		});
	});
	function d(e, t) {
		return Pf(e, (t === "left" || t === "right" ? u.value?.width : u.value?.height) ?? 0);
	}
	function f(e) {
		return !u.value && Nf(e) ? parseFloat(e) : 0;
	}
	function p(e, t) {
		return t ? `calc(${t}% + ${e}px)` : `${e}px`;
	}
	let m = /* @__PURE__ */ P(!1), h = -1;
	z(() => [u.value?.width, u.value?.height], () => {
		m.value = !0, window.clearTimeout(h), h = window.setTimeout(() => m.value = !1, 100);
	}), Fe(() => window.clearTimeout(h));
	let g = X(() => {
		let t = /* @__PURE__ */ new Map(), n = e.overlaps ?? [];
		for (let e of n.filter((e) => e.includes(":"))) {
			let [n, o] = e.split(":");
			if (!r.value.includes(n) || !r.value.includes(o)) continue;
			let s = i.get(n), c = i.get(o), l = a.get(n), u = a.get(o);
			s && c && l && u && (t.set(o, {
				position: s.value,
				amount: d(l.value, s.value)
			}), t.set(n, {
				position: c.value,
				amount: -d(u.value, c.value)
			}));
		}
		return t;
	}), _ = X(() => {
		let e = [...new Set([...o.values()].map((e) => e.value))].sort((e, t) => e - t), t = [];
		for (let n of e) {
			let e = r.value.filter((e) => o.get(e)?.value === n);
			t.push(...e);
		}
		return E_(t, i, a, s, d, f);
	}), v = X(() => !m.value && !Array.from(c.values()).some((e) => e.value)), y = X(() => _.value[_.value.length - 1].layer), b = /* @__PURE__ */ L(() => {
		let { percent: e } = _.value[_.value.length - 1];
		return {
			"--v-layout-left": p(y.value.left, e.left),
			"--v-layout-right": p(y.value.right, e.right),
			"--v-layout-top": p(y.value.top, 0),
			"--v-layout-bottom": p(y.value.bottom, 0),
			...v.value ? void 0 : { transition: "none" }
		};
	}), x = X(() => _.value.slice(1).map(({ id: e }, t) => {
		let { layer: n } = _.value[t], r = a.get(e), o = i.get(e);
		return {
			id: e,
			...n,
			size: d(r.value, o.value),
			position: o.value
		};
	})), S = (e) => x.value.find((t) => t.id === e), C = Im("createLayout"), w = /* @__PURE__ */ P(!1);
	return Qi(() => {
		w.value = !0;
	}), yr(y_, {
		register: (e, { id: t, order: l, position: f, layoutSize: m, elementSize: h, active: y, disableTransitions: b, absolute: S }) => {
			o.set(t, l), i.set(t, f), a.set(t, m), s.set(t, y), b && c.set(t, b);
			let T = ip(b_, C?.vnode).indexOf(e);
			T > -1 ? r.value.splice(T, 0, t) : r.value.push(t);
			let E = X(() => x.value.findIndex((e) => e.id === t)), D = X(() => n.value + (w.value ? _.value.length * 2 : 0) - E.value * 2);
			return {
				layoutItemStyles: X(() => {
					let e = f.value === "left" || f.value === "right", r = f.value === "right", i = f.value === "bottom", a = r || i ? 1 : -1, o = `calc(${100 * a}% + ${a}px)`, s = `translate${e ? "X" : "Y"}`, c = {
						[f.value]: 0,
						zIndex: D.value,
						transform: `${s}(${y.value ? "0px" : o})`,
						position: S.value || n.value !== x_ ? "absolute" : "fixed",
						...v.value ? void 0 : { transition: "none" }
					}, l = Nf(h.value) && u.value ? d(h.value, f.value) : h.value, m = { ...x.value[E.value] };
					x.value[E.value] || ku(`[Vuetify] Could not find layout item "${t}"`);
					let b = g.value.get(t);
					b && (m[b.position] += b.amount);
					let { percent: C } = _.value[E.value], w = p(m.left, C.left), T = p(m.right, C.right), ee = p(m.top, C.top), te = p(m.bottom, C.bottom);
					return {
						...c,
						height: e ? `calc(100% - ${ee} - ${te})` : l ? Z(l) : void 0,
						left: r ? void 0 : w,
						right: r ? T : void 0,
						top: f.value === "bottom" ? void 0 : ee,
						bottom: f.value === "top" ? void 0 : te,
						width: e ? l ? Z(l) : void 0 : `calc(100% - ${w} - ${T})`
					};
				}),
				layoutItemScrimStyles: X(() => ({ zIndex: D.value - 1 })),
				zIndex: D
			};
		},
		unregister: (e) => {
			o.delete(e), i.delete(e), a.delete(e), s.delete(e), c.delete(e), r.value = r.value.filter((t) => t !== e);
		},
		mainRect: y,
		mainStyles: b,
		getLayoutItem: S,
		items: x,
		layoutRect: u,
		rootZIndex: n
	}), {
		layoutClasses: /* @__PURE__ */ L(() => ["v-layout", { "v-layout--full-height": e.fullHeight }]),
		layoutStyles: /* @__PURE__ */ L(() => ({
			zIndex: t ? n.value : void 0,
			position: t ? "relative" : void 0,
			overflow: t ? "hidden" : void 0
		})),
		getLayoutItem: S,
		items: x,
		layoutRect: u,
		layoutRef: l
	};
}
// node_modules/vuetify/lib/composables/rules/rules.js
var O_ = Symbol.for("vuetify:rules");
function k_(e) {
	let t = br(O_, null);
	if (!e) {
		if (!t) throw Error("Could not find Vuetify rules injection");
		return t.aliases;
	}
	return t?.resolve(e) ?? /* @__PURE__ */ L(e);
}
// node_modules/vuetify/lib/framework.js
function A_(e = {}) {
	let { blueprint: t, ...n } = e, r = tp(t, n), { aliases: i = {}, components: a = {}, directives: o = {} } = r, s = Ne();
	return s.run(() => {
		let e = Vm(r.defaults), t = Kg(r.display, r.ssr), n = g_(r.theme), c = Sh(r.icons), l = Rh(r.locale), u = Bg(r.date, l), d = e_(r.goTo, l);
		function f(s) {
			for (let e in o) s.directive(e, o[e]);
			for (let e in a) s.component(e, a[e]);
			for (let e in i) s.component(e, qm({
				...i[e],
				name: e,
				aliasName: i[e].name
			}));
			let f = Ne();
			if (f.run(() => {
				n.install(s);
			}), s.onUnmount(() => f.stop()), s.provide(zm, e), s.provide(Bm, e), s.provide(Hg, t), s.provide(i_, n), s.provide(ph, c), s.provide(Lh, l), s.provide(Rg, u.options), s.provide(zg, u.instance), s.provide(Yg, d), Cf && r.ssr) {
				if (s.$nuxt) s.$nuxt.hook("app:suspense:resolve", () => {
					t.update();
				});
				else {
					let { mount: e } = s;
					s.mount = (...n) => {
						let r = e(...n);
						return Zn(() => t.update()), s.mount = e, r;
					};
				}
			}
			s.mixin({ computed: { $vuetify() {
				return /* @__PURE__ */ Zt({
					defaults: j_.call(this, zm),
					display: j_.call(this, Hg),
					theme: j_.call(this, i_),
					icons: j_.call(this, ph),
					locale: j_.call(this, Lh),
					date: j_.call(this, zg)
				});
			} } });
		}
		function p() {
			s.stop();
		}
		return {
			install: f,
			unmount: p,
			defaults: e,
			display: t,
			theme: n,
			icons: c,
			locale: l,
			date: u,
			goTo: d
		};
	});
}
A_.version = "4.3.0";
function j_(e) {
	let t = this.$, n = t.parent?.provides ?? t.vnode.appContext?.provides;
	if (n && e in n) return n[e];
}
// node_modules/vuetify/lib/components/VApp/VApp.js
var M_ = Q({
	...Fm(),
	...Hf(S_(), ["fullHeight"]),
	...a_()
}, "VApp"), N_ = $()({
	name: "VApp",
	props: M_(),
	setup(e, { slots: t }) {
		let n = __(e), { layoutClasses: r, getLayoutItem: i, items: a, layoutRef: o } = D_({
			...e,
			fullHeight: !0
		}), { rtlClasses: s } = Hh();
		return uh(() => G("div", {
			ref: o,
			class: j([
				"v-application",
				n.themeClasses.value,
				r.value,
				s.value,
				e.class
			]),
			style: A([e.style])
		}, [G("div", { class: "v-application__wrap" }, [t.default?.()])])), {
			getLayoutItem: i,
			items: a,
			theme: n
		};
	}
});
// node_modules/vuetify/lib/components/VToolbar/toolbar.js
function P_(e, t) {
	return {
		contentHeight: X(() => parseInt(Number(e.height) + (e.density === "prominent" ? Number(e.height) : 0) - (e.density === "comfortable" ? 8 : 0) - (e.density === "compact" ? 16 : 0), 10)),
		extensionHeight: X(() => t.value ? parseInt(Number(e.extensionHeight) + (e.density === "prominent" ? Number(e.extensionHeight) : 0) - (e.density === "comfortable" ? 4 : 0) - (e.density === "compact" ? 8 : 0), 10) : 0)
	};
}
// node_modules/vuetify/lib/composables/tag.js
var F_ = Q({ tag: {
	type: [
		String,
		Object,
		Function
	],
	default: "div"
} }, "tag"), I_ = Q({
	text: String,
	...Fm(),
	...F_()
}, "VToolbarTitle"), L_ = $()({
	name: "VToolbarTitle",
	props: I_(),
	setup(e, { slots: t }) {
		return uh(() => {
			let n = !!(t.default || t.text || e.text);
			return K(e.tag, {
				class: j(["v-toolbar-title", e.class]),
				style: A(e.style)
			}, { default: () => [n && G("div", { class: "v-toolbar-title__placeholder" }, [t.text ? t.text() : e.text, t.default?.()])] });
		}), {};
	}
}), R_ = Q({
	disabled: Boolean,
	group: Boolean,
	hideOnLeave: Boolean,
	leaveAbsolute: Boolean,
	mode: String,
	origin: String
}, "transition");
function z_(e, t, n) {
	return $()({
		name: e,
		props: R_({
			mode: n,
			origin: t
		}),
		setup(t, { slots: n }) {
			let r = {
				onBeforeEnter(e) {
					t.origin && (e.style.transformOrigin = t.origin);
				},
				onLeave(e) {
					if (t.leaveAbsolute) {
						let { offsetTop: t, offsetLeft: n, offsetWidth: r, offsetHeight: i } = e;
						e._transitionInitialStyles = {
							position: e.style.position,
							top: e.style.top,
							left: e.style.left,
							width: e.style.width,
							height: e.style.height
						}, e.style.position = "absolute", e.style.top = `${t}px`, e.style.left = `${n}px`, e.style.width = `${r}px`, e.style.height = `${i}px`;
					}
					t.hideOnLeave && e.style.setProperty("display", "none", "important");
				},
				onAfterLeave(e) {
					if (t.leaveAbsolute && e?._transitionInitialStyles) {
						let { position: t, top: n, left: r, width: i, height: a } = e._transitionInitialStyles;
						delete e._transitionInitialStyles, e.style.position = t || "", e.style.top = n || "", e.style.left = r || "", e.style.width = i || "", e.style.height = a || "";
					}
				}
			};
			return () => tc(t.group ? Pl : wc, {
				name: t.disabled ? "" : e,
				css: !t.disabled,
				...t.group ? void 0 : { mode: t.mode },
				...t.disabled ? {} : r
			}, n.default);
		}
	});
}
function B_(e, t, n = "in-out") {
	return $()({
		name: e,
		props: {
			mode: {
				type: String,
				default: n
			},
			disabled: {
				type: Boolean,
				default: Df()
			},
			group: Boolean,
			hideOnLeave: Boolean
		},
		setup(n, { slots: r }) {
			let i = n.group ? Pl : wc;
			return () => tc(i, {
				name: n.disabled ? "" : e,
				css: !n.disabled,
				...n.disabled ? {} : {
					...t,
					onLeave: (e) => {
						n.hideOnLeave ? e.style.setProperty("display", "none", "important") : t.onLeave?.(e);
					}
				}
			}, r.default);
		}
	});
}
// node_modules/vuetify/lib/components/transitions/expand-transition.js
function V_(e = "", t = "y") {
	return {
		onBeforeEnter(e) {
			e._parent = e.parentNode, e._initialStyle = {
				transition: e.style.transition,
				overflow: e.style.overflow,
				width: e.style.width,
				height: e.style.height
			};
		},
		onEnter(n) {
			let r = n._initialStyle;
			if (!r) return;
			n.style.setProperty("transition", "none", "important"), n.style.overflow = "hidden";
			let i = `${n.offsetWidth}px`, a = `${n.offsetHeight}px`;
			["x", "both"].includes(t) && (n.style.width = "0"), ["y", "both"].includes(t) && (n.style.height = "0"), n.offsetHeight, n.style.transition = r.transition, e && n._parent && n._parent.classList.add(e), requestAnimationFrame(() => {
				["x", "both"].includes(t) && (n.style.width = i), ["y", "both"].includes(t) && (n.style.height = a);
			});
		},
		onAfterEnter: r,
		onEnterCancelled: r,
		onLeave(e) {
			e._initialStyle = {
				transition: "",
				overflow: e.style.overflow,
				width: e.style.width,
				height: e.style.height
			}, e.style.overflow = "hidden", ["x", "both"].includes(t) && (e.style.width = `${e.offsetWidth}px`), ["y", "both"].includes(t) && (e.style.height = `${e.offsetHeight}px`), e.offsetHeight, requestAnimationFrame(() => {
				["x", "both"].includes(t) && (e.style.width = "0"), ["y", "both"].includes(t) && (e.style.height = "0");
			});
		},
		onAfterLeave: n,
		onLeaveCancelled: n
	};
	function n(t) {
		e && t._parent && t._parent.classList.remove(e), r(t);
	}
	function r(e) {
		if (!e._initialStyle) return;
		let { width: n, height: r } = e._initialStyle;
		e.style.overflow = e._initialStyle.overflow, n != null && ["x", "both"].includes(t) && (e.style.width = n), r != null && ["y", "both"].includes(t) && (e.style.height = r), delete e._initialStyle;
	}
}
// node_modules/vuetify/lib/components/transitions/dialog-transition.js
var H_ = Q({ target: [Object, Array] }, "v-dialog-transition"), U_ = /* @__PURE__ */ new WeakMap(), W_ = $()({
	name: "VDialogTransition",
	props: H_(),
	setup(e, { slots: t }) {
		let n = {
			onBeforeEnter(e) {
				e.style.pointerEvents = "none", e.style.visibility = "hidden";
			},
			async onEnter(t, n) {
				await new Promise((e) => requestAnimationFrame(e)), await new Promise((e) => requestAnimationFrame(e)), t.style.visibility = "";
				let r = K_(e.target, t), { x: i, y: a, sx: o, sy: s, speed: c } = r;
				if (U_.set(t, r), Df()) Bp(t, [{ opacity: 0 }, {}], {
					duration: 125 * c,
					easing: th
				}).finished.then(() => n());
				else {
					let e = Bp(t, [{
						transform: `translate(${i}px, ${a}px) scale(${o}, ${s})`,
						opacity: 0
					}, {}], {
						duration: 225 * c,
						easing: th
					});
					G_(t)?.forEach((e) => {
						Bp(e, [
							{ opacity: 0 },
							{
								opacity: 0,
								offset: .33
							},
							{}
						], {
							duration: 450 * c,
							easing: eh
						});
					}), e.finished.then(() => n());
				}
			},
			onAfterEnter(e) {
				e.style.removeProperty("pointer-events");
			},
			onBeforeLeave(e) {
				e.style.pointerEvents = "none";
			},
			async onLeave(t, n) {
				await new Promise((e) => requestAnimationFrame(e));
				let r;
				r = !U_.has(t) || Array.isArray(e.target) || e.target.offsetParent || e.target.getClientRects().length ? K_(e.target, t) : U_.get(t);
				let { x: i, y: a, sx: o, sy: s, speed: c } = r;
				Df() ? Bp(t, [{}, { opacity: 0 }], {
					duration: 85 * c,
					easing: nh
				}).finished.then(() => n()) : (Bp(t, [{}, {
					transform: `translate(${i}px, ${a}px) scale(${o}, ${s})`,
					opacity: 0
				}], {
					duration: 125 * c,
					easing: nh
				}).finished.then(() => n()), G_(t)?.forEach((e) => {
					Bp(e, [
						{},
						{
							opacity: 0,
							offset: .2
						},
						{ opacity: 0 }
					], {
						duration: 250 * c,
						easing: eh
					});
				}));
			},
			onAfterLeave(e) {
				e.style.removeProperty("pointer-events");
			}
		};
		return () => e.target ? K(wc, Y({ name: "dialog-transition" }, n, { css: !1 }), t) : K(wc, { name: "dialog-transition" }, t);
	}
});
function G_(e) {
	let t = e.querySelector(":scope > .v-card, :scope > .v-sheet, :scope > .v-list")?.children;
	return t && [...t];
}
function K_(e, t) {
	let n = Lp(e), r = zp(t), [i, a] = getComputedStyle(t).transformOrigin.split(" ").map((e) => parseFloat(e)), [o, s] = getComputedStyle(t).getPropertyValue("--v-overlay-anchor-origin").split(" "), c = n.left + n.width / 2;
	o === "left" || s === "left" ? c -= n.width / 2 : (o === "right" || s === "right") && (c += n.width / 2);
	let l = n.top + n.height / 2;
	o === "top" || s === "top" ? l -= n.height / 2 : (o === "bottom" || s === "bottom") && (l += n.height / 2);
	let u = n.width / r.width, d = n.height / r.height, f = Math.max(1, u, d), p = u / f || 0, m = d / f || 0, h = r.width * r.height / (window.innerWidth * window.innerHeight), g = h > .12 ? Math.min(1.5, (h - .12) * 10 + 1) : 1;
	return {
		x: c - (i + r.left),
		y: l - (a + r.top),
		sx: p,
		sy: m,
		speed: g
	};
}
z_("fab-transition", "center center", "out-in"), z_("dialog-bottom-transition"), z_("dialog-top-transition");
var q_ = z_("fade-transition"), J_ = z_("scale-transition");
z_("scroll-x-transition"), z_("scroll-x-reverse-transition"), z_("scroll-y-transition"), z_("scroll-y-reverse-transition"), z_("slide-x-transition"), z_("slide-x-reverse-transition");
var Y_ = z_("slide-y-transition");
z_("slide-y-reverse-transition");
var X_ = B_("expand-transition", V_()), Z_ = B_("expand-x-transition", V_("", "x"));
B_("expand-both-transition", V_("", "both"));
// node_modules/vuetify/lib/components/VDefaultsProvider/VDefaultsProvider.js
var Q_ = Q({
	defaults: Object,
	disabled: Boolean,
	reset: [Number, String],
	root: [Boolean, String],
	scoped: Boolean
}, "VDefaultsProvider"), $_ = $(!1)({
	name: "VDefaultsProvider",
	props: Q_(),
	setup(e, { slots: t }) {
		let { defaults: n, disabled: r, reset: i, root: a, scoped: o } = /* @__PURE__ */ yn(e);
		return Um(n, {
			reset: i,
			root: a,
			scoped: o,
			disabled: r
		}), () => t.default?.();
	}
}), ev = Q({
	height: [Number, String],
	maxHeight: [Number, String],
	maxWidth: [Number, String],
	minHeight: [Number, String],
	minWidth: [Number, String],
	width: [Number, String]
}, "dimension");
function tv(e) {
	return { dimensionStyles: X(() => {
		let t = {}, n = Z(e.height), r = Z(e.maxHeight), i = Z(e.maxWidth), a = Z(e.minHeight), o = Z(e.minWidth), s = Z(e.width);
		return n && (t.height = n), r && (t.maxHeight = r), i && (t.maxWidth = i), a && (t.minHeight = a), o && (t.minWidth = o), s && (t.width = s), t;
	}) };
}
// node_modules/vuetify/lib/components/VResponsive/VResponsive.js
function nv(e) {
	return { aspectStyles: X(() => {
		let t = Number(e.aspectRatio);
		return t ? { paddingBottom: String(1 / t * 100) + "%" } : void 0;
	}) };
}
var rv = Q({
	aspectRatio: [String, Number],
	contentClass: null,
	inline: Boolean,
	...Fm(),
	...ev()
}, "VResponsive"), iv = $()({
	name: "VResponsive",
	props: rv(),
	setup(e, { slots: t }) {
		let { aspectStyles: n } = nv(e), { dimensionStyles: r } = tv(e);
		return uh(() => G("div", {
			class: j([
				"v-responsive",
				{ "v-responsive--inline": e.inline },
				e.class
			]),
			style: A([r.value, e.style])
		}, [
			G("div", {
				class: "v-responsive__sizer",
				style: A(n.value)
			}, null),
			t.additional?.(),
			t.default && G("div", { class: j(["v-responsive__content", e.contentClass]) }, [t.default()])
		])), {};
	}
});
// node_modules/vuetify/lib/composables/color.js
function av(e) {
	return op(() => {
		let { class: t, style: n } = lv(e);
		return {
			colorClasses: t,
			colorStyles: n
		};
	});
}
function ov(e) {
	let { colorClasses: t, colorStyles: n } = av(() => ({ text: I(e) }));
	return {
		textColorClasses: t,
		textColorStyles: n
	};
}
function sv(e) {
	let { colorClasses: t, colorStyles: n } = av(() => ({ background: I(e) }));
	return {
		backgroundColorClasses: t,
		backgroundColorStyles: n
	};
}
function cv(e) {
	return {
		text: /* @__PURE__ */ Bu(e.text) ? e.text.replace(/^text-/, "") : e.text,
		background: /* @__PURE__ */ Bu(e.background) ? e.background.replace(/^bg-/, "") : e.background
	};
}
function lv(e) {
	let t = cv(I(e)), n = [], r = {};
	if (t.background) {
		if (ym(t.background)) {
			if (r.backgroundColor = t.background, !t.text && bm(t.background)) {
				let e = Cm(t.background);
				/* @__PURE__ */ Vu(e.a) && e.a !== 1 || n.push(Pm(e) ? "v-theme-on-dark" : "v-theme-on-light");
			}
		} else n.push(`bg-${t.background}`);
	}
	return t.text && (ym(t.text) ? (r.color = t.text, r.caretColor = t.text) : n.push(`text-${t.text}`)), {
		class: n,
		style: r
	};
}
// node_modules/vuetify/lib/composables/rounded.js
var uv = /^-?\d*\.?\d+([a-z%]{0,4})$/i;
function dv(e) {
	return String(e).trim().split(/\s+/);
}
function fv(e) {
	return e.toLowerCase().match(uv)?.at(1)?.startsWith("x") === !1;
}
function pv(e) {
	return typeof e == "string" && !!e && (e.includes("(") || dv(e).every(fv));
}
var mv = Q({
	rounded: {
		type: [
			Boolean,
			Number,
			String
		],
		default: void 0
	},
	tile: Boolean
}, "rounded");
function hv(e, t = Lm()) {
	return {
		roundedClasses: X(() => {
			let n = /* @__PURE__ */ dn(e) ? e.value : e.rounded, r = !/* @__PURE__ */ dn(e) && e.tile, i = [];
			if (r || n === !1 || String(n) === "0") i.push("rounded-0");
			else if (n === !0 || n === "") i.push(`${t}--rounded`);
			else if (/* @__PURE__ */ Bu(n) && !pv(n)) for (let e of dv(n)) i.push(`rounded-${e}`);
			return i;
		}),
		roundedStyles: X(() => {
			let t = /* @__PURE__ */ dn(e) ? e.value : e.rounded;
			return (!pv(t) || String(t) === "0") && (typeof t != "number" || t === 0) ? {} : { borderRadius: Z(t) };
		})
	};
}
// node_modules/vuetify/lib/composables/transition.js
var gv = Q({ transition: {
	type: null,
	default: "fade-transition",
	validator: (e) => e !== !0
} }, "transition"), _v = (e, { slots: t }) => {
	let { transition: n, disabled: r, group: i, target: a, ...o } = e, { component: s = i ? Pl : wc, ...c } = /* @__PURE__ */ Uu(n) ? n : {}, l;
	return l = /* @__PURE__ */ Uu(n) ? Y(c, Ep({
		disabled: r,
		group: i,
		target: a
	}), o) : Y({ name: r || !n ? "" : n }, o), tc(s, l, t);
};
// node_modules/vuetify/lib/directives/intersect/index.js
function vv(e, t) {
	if (!wf) return;
	let n = t.modifiers || {}, r = t.value, i = /* @__PURE__ */ zu(r) || !/* @__PURE__ */ Uu(r) ? r : r.handler, a = /* @__PURE__ */ zu(r) || !/* @__PURE__ */ Uu(r) ? {} : r.options, o = new IntersectionObserver((r = [], a) => {
		let o = e._observe?.[t.instance.$.uid];
		if (!o) return;
		let s = r.some((e) => e.isIntersecting);
		i && (!n.quiet || o.init) && (!n.once || s || o.init) && i(s, r, a), s && n.once ? yv(e, t) : o.init = !0;
	}, a);
	e._observe = Object(e._observe), e._observe[t.instance.$.uid] = {
		init: !1,
		observer: o
	}, o.observe(e);
}
function yv(e, t) {
	let n = e._observe?.[t.instance.$.uid];
	n && (n.observer.unobserve(e), delete e._observe[t.instance.$.uid]);
}
var bv = {
	mounted: vv,
	unmounted: yv,
	updated: (e, t) => {
		e._observe?.[t.instance.$.uid] && (yv(e, t), vv(e, t));
	}
}, xv = Q({
	absolute: Boolean,
	alt: String,
	cover: Boolean,
	color: String,
	draggable: {
		type: [Boolean, String],
		default: void 0
	},
	eager: Boolean,
	gradient: String,
	imageClass: null,
	lazySrc: String,
	options: {
		type: Object,
		default: () => ({
			root: void 0,
			rootMargin: void 0,
			threshold: void 0
		})
	},
	sizes: String,
	src: {
		type: [String, Object],
		default: ""
	},
	crossorigin: String,
	referrerpolicy: String,
	srcset: String,
	position: String,
	...rv(),
	...Fm(),
	...mv(),
	...gv()
}, "VImg"), Sv = $()({
	name: "VImg",
	directives: { vIntersect: bv },
	inheritAttrs: !1,
	props: xv(),
	emits: {
		loadstart: (e) => !0,
		load: (e) => !0,
		error: (e) => !0
	},
	setup(e, { attrs: t, emit: n, slots: r }) {
		let { backgroundColorClasses: i, backgroundColorStyles: a } = sv(() => e.color), { roundedClasses: o, roundedStyles: s } = hv(e), c = Im("VImg"), l = /* @__PURE__ */ P(""), u = /* @__PURE__ */ N(), d = /* @__PURE__ */ P(e.eager ? "loading" : "idle"), f = /* @__PURE__ */ P(), p = /* @__PURE__ */ P(), m = !1, h = X(() => /* @__PURE__ */ Uu(e.src) ? {
			src: e.src.src,
			srcset: e.srcset || e.src.srcset,
			lazySrc: e.lazySrc || e.src.lazySrc,
			aspect: Number(e.aspectRatio || e.src.aspect || 0)
		} : {
			src: e.src,
			srcset: e.srcset,
			lazySrc: e.lazySrc,
			aspect: Number(e.aspectRatio || 0)
		}), g = X(() => h.value.aspect || f.value / p.value || 0);
		z(() => e.src, () => {
			_(d.value !== "idle");
		}), z(g, (e, t) => {
			!e && t && u.value && S(u.value);
		}), z(u, (e) => {
			e && d.value !== "idle" && (g.value || S(e), b(e), m && (m = !1, n("load", e.currentSrc || h.value.src)));
		}), Zi(() => _());
		function _(t) {
			if (!(e.eager && t) && (!wf || t || e.eager)) {
				if (d.value = "loading", h.value.lazySrc) {
					let e = new Image();
					e.src = h.value.lazySrc, S(e, null);
				}
				h.value.src && Zn(() => {
					n("loadstart", u.value?.currentSrc || h.value.src), setTimeout(() => {
						if (!c.isUnmounted) {
							if (u.value?.complete) {
								if (u.value.naturalWidth || y(), d.value === "error") return;
								g.value || S(u.value, null), d.value === "loading" && v();
							} else u.value && (g.value || S(u.value), b(u.value));
						}
					});
				});
			}
		}
		function v() {
			c.isUnmounted || (u.value ? (b(u.value), S(u.value), n("load", u.value.currentSrc || h.value.src)) : m = !0, d.value = "loaded");
		}
		function y() {
			c.isUnmounted || (d.value = "error", n("error", u.value?.currentSrc || h.value.src));
		}
		function b(e) {
			l.value = e.currentSrc || e.src;
		}
		let x = -1;
		ta(() => {
			clearTimeout(x);
		});
		function S(e, t = 100) {
			let n = () => {
				if (clearTimeout(x), c.isUnmounted) return;
				let { naturalHeight: r, naturalWidth: i } = e;
				r || i ? (f.value = i, p.value = r) : !e.complete && d.value === "loading" && t != null ? x = window.setTimeout(n, t) : (e.currentSrc.endsWith(".svg") || e.currentSrc.startsWith("data:image/svg+xml")) && (f.value = 1, p.value = 1);
			};
			n();
		}
		let C = /* @__PURE__ */ L(() => ({
			"v-img__img--cover": e.cover,
			"v-img__img--contain": !e.cover
		})), w = () => {
			if (!h.value.src || d.value === "idle") return null;
			let t = G("img", {
				class: j([
					"v-img__img",
					C.value,
					e.imageClass
				]),
				style: { objectPosition: e.position },
				crossorigin: e.crossorigin,
				src: h.value.src,
				srcset: h.value.srcset,
				alt: e.alt,
				referrerpolicy: e.referrerpolicy,
				draggable: e.draggable,
				sizes: e.sizes,
				ref: u,
				onLoad: v,
				onError: y
			}, null), n = r.sources?.();
			return K(_v, {
				transition: e.transition,
				appear: !0
			}, { default: () => [_r(n ? G("picture", { class: "v-img__picture" }, [n, t]) : t, [[Hc, d.value === "loaded"]])] });
		}, T = () => K(_v, { transition: e.transition }, { default: () => [h.value.lazySrc && d.value !== "loaded" && G("img", {
			class: j([
				"v-img__img",
				"v-img__img--preload",
				C.value
			]),
			style: { objectPosition: e.position },
			crossorigin: e.crossorigin,
			src: h.value.lazySrc,
			alt: e.alt,
			referrerpolicy: e.referrerpolicy,
			draggable: e.draggable
		}, null)] }), E = () => r.placeholder ? K(_v, {
			transition: e.transition,
			appear: !0
		}, { default: () => [(d.value === "loading" || d.value === "error" && !r.error) && G("div", { class: "v-img__placeholder" }, [r.placeholder()])] }) : null, D = () => r.error ? K(_v, {
			transition: e.transition,
			appear: !0
		}, { default: () => [d.value === "error" && G("div", { class: "v-img__error" }, [r.error()])] }) : null, ee = () => e.gradient ? G("div", {
			class: "v-img__gradient",
			style: { backgroundImage: `linear-gradient(${e.gradient})` }
		}, null) : null, te = /* @__PURE__ */ P(!1);
		{
			let e = z(g, (t) => {
				t && (requestAnimationFrame(() => {
					requestAnimationFrame(() => {
						te.value = !0;
					});
				}), e());
			});
		}
		return uh(() => {
			let n = iv.filterProps(e), [c, l] = Kf(t);
			return _r(K(iv, Y({
				class: [
					"v-img",
					{
						"v-img--absolute": e.absolute,
						"v-img--booting": !te.value,
						"v-img--fit-content": e.width === "fit-content"
					},
					i.value,
					o.value,
					e.class
				],
				style: [
					{ width: Z(e.width === "auto" ? f.value : e.width) },
					a.value,
					s.value,
					e.style
				]
			}, n, c, {
				aspectRatio: g.value,
				"aria-label": e.alt || void 0,
				role: e.alt ? "img" : void 0
			}), {
				additional: () => G(V, null, [
					K(w, l, null),
					K(T, null, null),
					K(ee, null, null),
					K(E, null, null),
					K(D, null, null)
				]),
				default: r.default
			}), [[
				bv,
				{
					handler: _,
					options: e.options
				},
				null,
				{ once: !0 }
			]]);
		}), {
			currentSrc: l,
			image: u,
			state: d,
			naturalWidth: f,
			naturalHeight: p
		};
	}
}), Cv = Q({ border: [
	Boolean,
	Number,
	String
] }, "border");
function wv(e, t = Lm()) {
	return { borderClasses: X(() => {
		let n = e.border;
		return n === !0 || n === "" ? `${t}--border` : /* @__PURE__ */ Bu(n) || n === 0 ? String(n).split(" ").map((e) => `border-${e}`) : [];
	}) };
}
// node_modules/vuetify/lib/composables/elevation.js
var Tv = Q({
	elevation: {
		type: [Number, String],
		validator: (e) => parseInt(e) >= 0
	},
	hoverElevation: {
		type: [Number, String],
		validator: (e) => parseInt(e) >= 0
	}
}, "elevation");
function Ev(e) {
	return { elevationClasses: /* @__PURE__ */ L(() => {
		let t = /* @__PURE__ */ dn(e) ? e.value : e.elevation, n = /* @__PURE__ */ dn(e) ? null : e.hoverElevation;
		return [.../* @__PURE__ */ qu(t) ? [] : [`elevation-${parseInt(t)}`], .../* @__PURE__ */ qu(n) ? [] : [`hover-elevation-${parseInt(n)}`]];
	}) };
}
// node_modules/vuetify/lib/composables/location.js
var Dv = {
	center: "center",
	top: "bottom",
	bottom: "top",
	left: "right",
	right: "left"
}, Ov = Q({ location: String }, "location");
function kv(e, t = !1, n) {
	let { isRtl: r } = Hh();
	return { locationStyles: X(() => {
		if (!e.location) return {};
		let { side: i, align: a } = kp(e.location.split(" ").length > 1 ? e.location : `${e.location} center`, r.value);
		function o(e) {
			return n ? n(e) : 0;
		}
		let s = {};
		return i !== "center" && (t ? s[Dv[i]] = `calc(100% - ${o(i)}px)` : s[i] = 0), a === "center" ? (i === "center" ? s.top = s.left = "50%" : s[{
			top: "left",
			bottom: "left",
			left: "top",
			right: "top"
		}[i]] = "50%", s.transform = {
			top: "translateX(-50%)",
			bottom: "translateX(-50%)",
			left: "translateY(-50%)",
			right: "translateY(-50%)",
			center: "translate(-50%, -50%)"
		}[i]) : t ? s[Dv[a]] = `calc(100% - ${o(a)}px)` : s[a] = 0, s;
	}) };
}
// node_modules/vuetify/lib/components/VToolbar/VToolbar.js
var Av = [
	null,
	"prominent",
	"default",
	"comfortable",
	"compact"
], jv = Q({
	absolute: Boolean,
	collapse: Boolean,
	collapsePosition: {
		type: String,
		default: "start"
	},
	color: String,
	density: {
		type: String,
		default: "default",
		validator: (e) => Av.includes(e)
	},
	extended: {
		type: Boolean,
		default: null
	},
	extensionHeight: {
		type: [Number, String],
		default: 48
	},
	flat: Boolean,
	floating: Boolean,
	height: {
		type: [Number, String],
		default: 64
	},
	image: String,
	title: String,
	...Cv(),
	...Fm(),
	...Tv(),
	...Ov(),
	...mv(),
	...F_({ tag: "header" }),
	...a_()
}, "VToolbar"), Mv = $()({
	name: "VToolbar",
	props: jv(),
	setup(e, { slots: t }) {
		let { backgroundColorClasses: n, backgroundColorStyles: r } = sv(() => e.color), { borderClasses: i } = wv(e), { elevationClasses: a } = Ev(e), { locationStyles: o } = kv(e), { roundedClasses: s, roundedStyles: c } = hv(e), { themeClasses: l } = __(e), { rtlClasses: u } = Hh(), d = /* @__PURE__ */ P(e.extended === null ? !!t.extension?.() : e.extended), { contentHeight: f, extensionHeight: p } = P_(e, d);
		return Um({ VBtn: { variant: "text" } }), uh(() => {
			let m = !!(e.title || t.title), h = !!(t.image || e.image), g = t.extension?.();
			return d.value = e.extended === null ? !!g : e.extended, K(e.tag, {
				class: j([
					"v-toolbar",
					`v-toolbar--collapse-${e.collapsePosition}`,
					{
						"v-toolbar--absolute": e.absolute,
						"v-toolbar--collapse": e.collapse,
						"v-toolbar--flat": e.flat,
						"v-toolbar--floating": e.floating,
						[`v-toolbar--density-${e.density}`]: !0
					},
					n.value,
					i.value,
					a.value,
					s.value,
					l.value,
					u.value,
					e.class
				]),
				style: A([
					r.value,
					o.value,
					c.value,
					e.style
				])
			}, { default: () => [
				h && G("div", {
					key: "image",
					class: "v-toolbar__image"
				}, [t.image ? K($_, {
					key: "image-defaults",
					disabled: !e.image,
					defaults: { VImg: {
						cover: !0,
						src: e.image
					} }
				}, t.image) : K(Sv, {
					key: "image-img",
					cover: !0,
					src: e.image
				}, null)]),
				K($_, { defaults: { VTabs: { height: Z(f.value) } } }, { default: () => [G("div", {
					class: "v-toolbar__content",
					style: { height: Z(f.value) }
				}, [
					t.prepend && G("div", { class: "v-toolbar__prepend" }, [t.prepend?.()]),
					m && K(L_, {
						key: "title",
						text: e.title
					}, { text: t.title }),
					t.default?.(),
					t.append && G("div", { class: "v-toolbar__append" }, [t.append?.()])
				])] }),
				K($_, { defaults: { VTabs: { height: Z(p.value) } } }, { default: () => [K(X_, null, { default: () => [d.value && G("div", {
					class: "v-toolbar__extension",
					style: { height: Z(p.value) }
				}, [g])] })] })
			] });
		}), {
			contentHeight: f,
			extensionHeight: p
		};
	}
}), Nv = Q({
	scrollTarget: { type: String },
	scrollThreshold: {
		type: [String, Number],
		default: 300
	}
}, "scroll");
function Pv(e, t = {}) {
	let { canScroll: n, layoutSize: r } = t, i = 0, a = 0, o = /* @__PURE__ */ N(null), s = /* @__PURE__ */ P(0), c = /* @__PURE__ */ P(0), l = /* @__PURE__ */ P(0), u = /* @__PURE__ */ P(!1), d = /* @__PURE__ */ P(!1), f = /* @__PURE__ */ P(!1), p = /* @__PURE__ */ P(!1), m = /* @__PURE__ */ P(!0), h = X(() => Number(e.scrollThreshold)), g = X(() => Yf((h.value - s.value) / h.value || 0));
	function _(e) {
		return {
			clientHeight: "window" in e ? window.innerHeight : e.clientHeight,
			scrollHeight: "window" in e ? document.documentElement.scrollHeight : e.scrollHeight
		};
	}
	function v() {
		let e = o.value;
		if (!e) return;
		let { clientHeight: t, scrollHeight: n } = _(e), i = n - t, a = r?.value || 0, s = h.value + a;
		m.value = i > s;
	}
	function y() {
		v();
	}
	function b() {
		let e = o.value;
		if (!e || n && !n.value) return;
		i = s.value, s.value = "window" in e ? e.pageYOffset : e.scrollTop;
		let t = e instanceof Window ? document.documentElement.scrollHeight : e.scrollHeight;
		a !== t && (t > a && v(), a = t), d.value = s.value < i, l.value = Math.abs(s.value - h.value);
		let { clientHeight: r, scrollHeight: c } = _(e), u = s.value + r >= c - 5;
		!d.value && u && s.value >= h.value && m.value && (p.value = !0);
		let g = Math.abs(s.value - i) > 100, y = s.value <= 5;
		(d.value && i - s.value > 1 && !u || g && s.value < h.value || y) && (p.value = !1), f.value = u;
	}
	return z(d, () => {
		c.value = c.value || s.value;
	}), z(u, () => {
		c.value = 0;
	}), Qi(() => {
		z(() => e.scrollTarget, (e) => {
			let t = e ? document.querySelector(e) : window;
			t ? t !== o.value && (o.value?.removeEventListener("scroll", b), o.value = t, o.value.addEventListener("scroll", b, { passive: !0 }), Promise.resolve().then(() => {
				v();
			})) : ku(`Unable to locate element with identifier ${e}`);
		}, { immediate: !0 }), window.addEventListener("resize", y, { passive: !0 });
	}), ta(() => {
		o.value?.removeEventListener("scroll", b), window.removeEventListener("resize", y);
	}), n && z(n, b, { immediate: !0 }), {
		scrollThreshold: h,
		currentScroll: s,
		currentThreshold: l,
		isScrollActive: u,
		scrollRatio: g,
		isScrollingUp: d,
		savedScroll: c,
		isAtBottom: f,
		reachedBottomWhileScrollingDown: p,
		hasEnoughScrollableSpace: m
	};
}
// node_modules/vuetify/lib/composables/ssrBoot.js
function Fv() {
	let e = /* @__PURE__ */ P(!1);
	return Qi(() => {
		window.requestAnimationFrame(() => {
			e.value = !0;
		});
	}), {
		ssrBootStyles: /* @__PURE__ */ L(() => e.value ? void 0 : { transition: "none !important" }),
		isBooted: /* @__PURE__ */ $t(e)
	};
}
// node_modules/vuetify/lib/components/VAppBar/VAppBar.js
var Iv = Q({
	scrollBehavior: String,
	modelValue: {
		type: Boolean,
		default: !0
	},
	location: {
		type: String,
		default: "top",
		validator: (e) => ["top", "bottom"].includes(e)
	},
	...Hf(jv(), ["location"]),
	...C_(),
	...Nv(),
	height: {
		type: [Number, String],
		default: 64
	}
}, "VAppBar"), Lv = $()({
	name: "VAppBar",
	props: Iv(),
	emits: { "update:modelValue": (e) => !0 },
	setup(e, { slots: t }) {
		let n = /* @__PURE__ */ N(), r = wh(e, "modelValue"), i = X(() => {
			let t = new Set(e.scrollBehavior?.split(" ") ?? []);
			return {
				hide: t.has("hide"),
				fullyHide: t.has("fully-hide"),
				inverted: t.has("inverted"),
				collapse: t.has("collapse"),
				elevate: t.has("elevate"),
				fadeImage: t.has("fade-image")
			};
		}), a = X(() => {
			let e = i.value;
			return e.hide || e.fullyHide || e.inverted || e.collapse || e.elevate || e.fadeImage || !r.value;
		}), o = P_(e, /* @__PURE__ */ L(() => e.extended ?? !!t.extension)), s = o.contentHeight, c = /* @__PURE__ */ L(() => n.value?.extensionHeight ?? o.extensionHeight.value), l = /* @__PURE__ */ L(() => s.value + c.value), { currentScroll: u, scrollThreshold: d, isScrollingUp: f, scrollRatio: p, isAtBottom: m, reachedBottomWhileScrollingDown: h, hasEnoughScrollableSpace: g } = Pv(e, {
			canScroll: a,
			layoutSize: l
		}), _ = /* @__PURE__ */ L(() => i.value.hide || i.value.fullyHide), v = X(() => e.collapse || i.value.collapse && (i.value.inverted ? p.value > 0 : p.value === 0)), y = X(() => e.flat || i.value.fullyHide && !r.value || i.value.elevate && (i.value.inverted ? u.value > 0 : u.value === 0)), b = X(() => i.value.fadeImage ? i.value.inverted ? 1 - p.value : p.value : void 0), x = X(() => i.value.hide && i.value.inverted ? 0 : _.value ? u.value < d.value || i.value.fullyHide ? l.value : s.value : l.value);
		Ch(() => !!e.scrollBehavior, () => {
			wr(() => {
				_.value ? i.value.inverted ? r.value = u.value > d.value : g.value ? h.value ? r.value = !1 : r.value = f.value && !m.value || u.value < d.value : r.value = !0 : r.value = !0;
			});
		});
		let { ssrBootStyles: S } = Fv(), { layoutItemStyles: C } = T_({
			id: e.name,
			order: X(() => parseInt(e.order, 10)),
			position: /* @__PURE__ */ L(() => e.location),
			layoutSize: x,
			elementSize: /* @__PURE__ */ P(void 0),
			active: r,
			absolute: /* @__PURE__ */ L(() => e.absolute)
		});
		return uh(() => {
			let r = Hf(Mv.filterProps(e), ["location"]);
			return K(Mv, Y({
				ref: n,
				class: [
					"v-app-bar",
					{ "v-app-bar--bottom": e.location === "bottom" },
					e.class
				],
				style: [{
					...C.value,
					"--v-toolbar-image-opacity": b.value,
					height: void 0,
					...S.value
				}, e.style]
			}, r, {
				collapse: v.value,
				flat: y.value
			}), t);
		}), {};
	}
}), Rv = [
	null,
	"default",
	"comfortable",
	"compact"
], zv = Q({ density: {
	type: String,
	default: "default",
	validator: (e) => Rv.includes(e)
} }, "density");
function Bv(e, t = Lm()) {
	return { densityClasses: /* @__PURE__ */ L(() => `${t}--density-${e.density}`) };
}
// node_modules/vuetify/lib/composables/size.js
var Vv = [
	"x-small",
	"small",
	"default",
	"large",
	"x-large"
], Hv = Q({ size: {
	type: [String, Number],
	default: "default"
} }, "size");
function Uv(e, t = Lm()) {
	return op(() => {
		let n = e.size, r, i;
		return sp(Vv, n) ? r = `${t}--size-${n}` : n && (i = {
			width: Z(n),
			height: Z(n)
		}), {
			sizeClasses: r,
			sizeStyles: i
		};
	});
}
// node_modules/vuetify/lib/composables/variant.js
var Wv = [
	"elevated",
	"flat",
	"tonal",
	"outlined",
	"text",
	"plain"
];
function Gv(e, t) {
	return G(V, null, [e && G("span", {
		key: "overlay",
		class: j(`${t}__overlay`)
	}, null), G("span", {
		key: "underlay",
		class: j(`${t}__underlay`)
	}, null)]);
}
var Kv = Q({
	color: String,
	variant: {
		type: String,
		default: "elevated",
		validator: (e) => Wv.includes(e)
	}
}, "variant");
function qv(e, t = Lm()) {
	let n = /* @__PURE__ */ L(() => {
		let { variant: n } = I(e);
		return `${t}--variant-${n}`;
	}), { colorClasses: r, colorStyles: i } = av(() => {
		let { variant: t, color: n } = I(e);
		return { [["elevated", "flat"].includes(t) ? "background" : "text"]: n };
	});
	return {
		colorClasses: r,
		colorStyles: i,
		variantClasses: n
	};
}
// node_modules/vuetify/lib/components/VBtnGroup/VBtnGroup.js
var Jv = Q({
	baseColor: String,
	connected: Boolean,
	divided: Boolean,
	direction: {
		type: String,
		default: "horizontal"
	},
	...Cv(),
	...Fm(),
	...zv(),
	...Tv(),
	...mv(),
	...Hv({ size: void 0 }),
	...F_(),
	...a_(),
	...Kv()
}, "VBtnGroup"), Yv = $()({
	name: "VBtnGroup",
	props: Jv(),
	setup(e, { slots: t }) {
		let { themeClasses: n } = __(e), { densityClasses: r } = Bv(e), { borderClasses: i } = wv(e), { elevationClasses: a } = Ev(e), { roundedClasses: o, roundedStyles: s } = hv(e);
		Um({ VBtn: {
			height: /* @__PURE__ */ L(() => e.direction === "horizontal" && e.size == null ? "auto" : null),
			baseColor: /* @__PURE__ */ L(() => e.baseColor),
			color: /* @__PURE__ */ L(() => e.color),
			density: /* @__PURE__ */ L(() => e.density),
			flat: !0,
			size: /* @__PURE__ */ L(() => e.size),
			variant: /* @__PURE__ */ L(() => e.variant)
		} }), uh(() => K(e.tag, {
			class: j([
				"v-btn-group",
				`v-btn-group--${e.direction}`,
				{
					"v-btn-group--connected": e.connected,
					"v-btn-group--divided": e.divided,
					"v-btn-group--has-size": e.size != null
				},
				`v-btn-group--size-${e.size ?? "default"}`,
				n.value,
				i.value,
				r.value,
				a.value,
				o.value,
				e.class
			]),
			style: A([s.value, e.style])
		}, t));
	}
}), Xv = Q({
	modelValue: {
		type: null,
		default: void 0
	},
	multiple: Boolean,
	mandatory: [Boolean, String],
	max: Number,
	selectedClass: String,
	disabled: Boolean
}, "group"), Zv = Q({
	value: null,
	disabled: Boolean,
	selectedClass: String
}, "group-item");
function Qv(e, t, n = !0) {
	let r = Im("useGroupItem");
	if (!r) throw Error("[Vuetify] useGroupItem composable must be used inside a component setup function");
	let i = oi();
	yr(Symbol.for(`${t.description}:id`), i);
	let a = br(t, null);
	if (!a) {
		if (!n) return a;
		throw Error(`[Vuetify] Could not find useGroup injection with symbol ${t.description}`);
	}
	let o = /* @__PURE__ */ L(() => e.value), s = X(() => !!(a.disabled.value || e.disabled));
	function c() {
		a?.register({
			id: i,
			value: o,
			disabled: s
		}, r);
	}
	function l() {
		a?.unregister(i);
	}
	c(), ta(() => l());
	let u = X(() => a.isSelected(i)), d = X(() => a.items.value[0].id === i), f = X(() => a.items.value[a.items.value.length - 1].id === i), p = X(() => u.value && [a.selectedClass.value, e.selectedClass]);
	return z(u, (e) => {
		r.emit("group:selected", { value: e });
	}, { flush: "sync" }), {
		id: i,
		isSelected: u,
		isFirst: d,
		isLast: f,
		toggle: () => a.select(i, !u.value),
		select: (e) => a.select(i, e),
		selectedClass: p,
		value: o,
		disabled: s,
		group: a,
		register: c,
		unregister: l
	};
}
function $v(e, t) {
	let n = !1, r = /* @__PURE__ */ Zt([]), i = wh(e, "modelValue", [], (e) => /* @__PURE__ */ Ju(e) ? [] : ty(r, /* @__PURE__ */ Ku(e) ? [null] : qf(e)), (t) => {
		let n = ny(r, t);
		return e.multiple ? n : n[0];
	}), a = Im("useGroup");
	function o(e, n) {
		let i = e, o = ip(Symbol.for(`${t.description}:id`), a?.vnode).indexOf(n);
		/* @__PURE__ */ Ju(F(i.value)) && (i.value = o, i.useIndexAsValue = !0), o > -1 ? r.splice(o, 0, i) : r.push(i);
	}
	function s(e) {
		if (n) return;
		c();
		let t = r.findIndex((t) => t.id === e);
		r.splice(t, 1);
	}
	function c() {
		let t = r.find((e) => !e.disabled);
		t && e.mandatory === "force" && !i.value.length && (i.value = [t.id]);
	}
	Qi(() => {
		c();
	}), ta(() => {
		n = !0;
	}), ea(() => {
		for (let e = 0; e < r.length; e++) r[e].useIndexAsValue && (r[e].value = e);
	});
	function l(t, n) {
		let a = r.find((e) => e.id === t);
		if (!(n && a?.disabled)) {
			if (e.multiple) {
				let r = i.value.slice(), a = r.findIndex((e) => e === t), o = ~a;
				if (n ??= !o, o && e.mandatory && r.length <= 1 || !o && /* @__PURE__ */ Vu(e.max) && r.length + 1 > e.max) return;
				a < 0 && n ? r.push(t) : a >= 0 && !n && r.splice(a, 1), i.value = r;
			} else {
				let r = i.value.includes(t);
				if (e.mandatory && r || !r && !n) return;
				i.value = n ?? !r ? [t] : [];
			}
		}
	}
	function u(t) {
		if (e.multiple && ku("This method is not supported when using \"multiple\" prop"), i.value.length) {
			let e = i.value[0], n = r.findIndex((t) => t.id === e), a = (n + t) % r.length, o = r[a];
			for (; o.disabled && a !== n;) a = (a + t) % r.length, o = r[a];
			if (o.disabled) return;
			i.value = [r[a].id];
		} else {
			let e = r.find((e) => !e.disabled);
			e && (i.value = [e.id]);
		}
	}
	let d = {
		register: o,
		unregister: s,
		selected: i,
		select: l,
		disabled: /* @__PURE__ */ L(() => e.disabled),
		prev: () => u(r.length - 1),
		next: () => u(1),
		isSelected: (e) => i.value.includes(e),
		selectedClass: /* @__PURE__ */ L(() => e.selectedClass),
		items: /* @__PURE__ */ L(() => r),
		getItemIndex: (e) => ey(r, e)
	};
	return yr(t, d), d;
}
function ey(e, t) {
	let n = ty(e, [t]);
	return n.length ? e.findIndex((e) => e.id === n[0]) : -1;
}
function ty(e, t) {
	let n = [];
	return t.forEach((t) => {
		let r = e.find((e) => Qm(t, e.value)), i = e[t];
		/* @__PURE__ */ Ju(r?.value) ? i?.useIndexAsValue && n.push(i.id) : n.push(r.id);
	}), n;
}
function ny(e, t) {
	let n = [];
	return t.forEach((t) => {
		let r = e.findIndex((e) => e.id === t);
		if (~r) {
			let t = e[r];
			n.push(/* @__PURE__ */ Ju(t.value) ? r : t.value);
		}
	}), n;
}
// node_modules/vuetify/lib/components/VBtnToggle/VBtnToggle.js
var ry = Symbol.for("vuetify:v-btn-toggle"), iy = Q({
	...Jv(),
	...Xv()
}, "VBtnToggle"), ay = $()({
	name: "VBtnToggle",
	props: iy(),
	emits: { "update:modelValue": (e) => !0 },
	setup(e, { slots: t }) {
		let { isSelected: n, next: r, prev: i, select: a, selected: o } = $v(e, ry);
		return uh(() => {
			let s = Yv.filterProps(e);
			return K(Yv, Y({ class: [
				"v-btn-toggle",
				{ "v-btn-toggle--has-color": !!e.color },
				e.class
			] }, s, { style: e.style }), { default: () => [t.default?.({
				isSelected: n,
				next: r,
				prev: i,
				select: a,
				selected: o
			})] });
		}), {
			next: r,
			prev: i,
			select: a
		};
	}
}), oy = Q({
	color: String,
	disabled: Boolean,
	start: Boolean,
	end: Boolean,
	icon: fh,
	opacity: [String, Number],
	...Fm(),
	...Hv(),
	...F_({ tag: "i" }),
	...a_()
}, "VIcon"), sy = $()({
	name: "VIcon",
	props: oy(),
	setup(e, { attrs: t, slots: n }) {
		let r = /* @__PURE__ */ P(), { themeClasses: i } = __(e), { iconData: a } = vh(() => r.value || e.icon), { sizeClasses: o } = Uv(e), { textColorClasses: s, textColorStyles: c } = ov(() => e.color);
		return uh(() => {
			let l = n.default?.();
			l && (r.value = np(l).filter((e) => e.type === cs && e.children && /* @__PURE__ */ Bu(e.children))[0]?.children);
			let u = !!(t.onClick || t.onClickOnce);
			return K(a.value.component, {
				tag: e.tag,
				icon: a.value.icon,
				class: j([
					"v-icon",
					"notranslate",
					i.value,
					o.value,
					s.value,
					{
						"v-icon--clickable": u,
						"v-icon--disabled": e.disabled,
						"v-icon--start": e.start,
						"v-icon--end": e.end
					},
					e.class
				]),
				style: A([
					{ "--v-icon-opacity": e.opacity },
					o.value ? void 0 : {
						fontSize: Z(e.size),
						height: Z(e.size),
						width: Z(e.size)
					},
					c.value,
					e.style
				]),
				role: u ? "button" : void 0,
				"aria-hidden": !u,
				tabindex: u ? e.disabled ? -1 : 0 : void 0
			}, { default: () => [l] });
		}), {};
	}
});
// node_modules/vuetify/lib/components/VProgressLinear/waves.js
function cy(e) {
	return Math.round(e * 1e3) / 1e3;
}
function ly(e) {
	return e > 10 && e < 95;
}
function uy(e, t, n, r, i, a = e) {
	let o = 2 * Math.PI / i, s = (e) => n + r * Math.sin(o * (e - a)), c = (e) => r * o * Math.cos(o * (e - a)), l = `M ${cy(e)} ${cy(s(e))}`;
	for (let n = e; n < t; n += i / 4) {
		let e = Math.min(n + i / 4, t), r = (e - n) / 3;
		l += ` C ${cy(n + r)} ${cy(s(n) + c(n) * r)} ${cy(e - r)} ${cy(s(e) - c(e) * r)} ${cy(e)} ${cy(s(e))}`;
	}
	return l;
}
function dy(e, t, n, r) {
	let i = r * 4, a = 2 * Math.PI / i;
	function o(i) {
		let o = i * a, s = Math.cos(o), c = Math.sin(o), l = t + n * Math.sin(r * o), u = n * r * Math.cos(r * o);
		return {
			x: e + l * s,
			y: e + l * c,
			dx: (u * s - l * c) * a / 3,
			dy: (u * c + l * s) * a / 3
		};
	}
	let s = o(0);
	return `M ${cy(s.x)} ${cy(s.y)}` + (/* @__PURE__ */ rd(i + 4)).map((e) => {
		let t = o(e), n = o(e + 1);
		return ` C ${cy(t.x + t.dx)} ${cy(t.y + t.dy)} ${cy(n.x - n.dx)} ${cy(n.y - n.dy)} ${cy(n.x)} ${cy(n.y)}`;
	}).join("");
}
// node_modules/vuetify/lib/composables/reveal.js
var fy = Q({ reveal: {
	type: [Boolean, Object],
	default: !1
} }, "reveal");
function py(e) {
	let t = /* @__PURE__ */ L(() => /* @__PURE__ */ Uu(e.reveal) ? Math.max(0, Number(e.reveal.duration ?? 900)) : 900), n = /* @__PURE__ */ P(e.reveal ? "initial" : "disabled");
	return Qi(async () => {
		e.reveal && (n.value = "initial", await new Promise((e) => requestAnimationFrame(e)), n.value = "pending", await new Promise((e) => setTimeout(e, t.value)), n.value = "done");
	}), {
		duration: t,
		state: n
	};
}
// node_modules/vuetify/lib/components/VProgressCircular/VProgressCircular.js
var my = 1.6, hy = 15, gy = 4, _y = Q({
	bgColor: String,
	color: String,
	indeterminate: [Boolean, String],
	rounded: Boolean,
	modelValue: {
		type: [Number, String],
		default: 0
	},
	rotate: {
		type: [Number, String],
		default: 0
	},
	shape: {
		type: String,
		default: "flat",
		validator: (e) => ["flat", "wavy"].includes(e)
	},
	variant: {
		type: String,
		default: void 0,
		validator: (e) => ["split"].includes(e)
	},
	transition: {
		type: [Boolean, Object],
		default: void 0
	},
	width: {
		type: [Number, String],
		default: 4
	},
	...Fm(),
	...fy(),
	...Hv(),
	...F_({ tag: "div" }),
	...a_()
}, "VProgressCircular"), vy = $()({
	name: "VProgressCircular",
	props: _y(),
	setup(e, { slots: t }) {
		let n = 2 * Math.PI * 20, r = /* @__PURE__ */ P(), { themeClasses: i } = __(e), { sizeClasses: a, sizeStyles: o } = Uv(e), { textColorClasses: s, textColorStyles: c } = ov(() => e.color), { textColorClasses: l, textColorStyles: u } = ov(() => e.bgColor), { width: d } = lf(r), { isIntersecting: f } = ff(r), { state: p, duration: m } = py(e), h = /* @__PURE__ */ L(() => p.value === "initial" ? 0 : Yf(parseFloat(e.modelValue), 0, 100)), g = /* @__PURE__ */ L(() => Number(e.width)), _ = /* @__PURE__ */ L(() => e.transition === !1 ? void 0 : Z(/* @__PURE__ */ Uu(e.transition) ? e.transition.duration : void 0, "ms")), v = /* @__PURE__ */ L(() => o.value ? Number(e.size) : d.value ? d.value : Math.max(g.value, 32)), y = /* @__PURE__ */ L(() => 20 / (1 - g.value / v.value) * 2), b = /* @__PURE__ */ L(() => g.value / v.value * y.value), x = /* @__PURE__ */ L(() => {
			let t = (100 - h.value) / 100 * n;
			return e.rounded && h.value > 0 && h.value < 100 ? Z(Math.min(n - .01, t + b.value)) : Z(t);
		}), S = X(() => {
			let t = Number(e.rotate);
			return e.rounded ? t + b.value / 2 / n * 360 : t;
		}), C = /* @__PURE__ */ L(() => e.shape === "wavy"), w = X(() => {
			if (e.variant !== "split" && !C.value) return;
			let t = y.value / v.value, r = C.value && (e.indeterminate || ly(h.value)) ? my * t : 0, i = Math.max(3, Math.floor(n / (hy * t))), a = y.value / 2, o = "A 20 20 0 1 1", s = e.rounded || C.value;
			return {
				waves: i,
				linecap: s ? "round" : "butt",
				gap: (gy * t + (s ? b.value : 0)) / n * 100,
				track: `M ${a + 20} ${a}` + ` ${o} ${a - 20} ${a} ${o} ${a + 20} ${a}`.repeat(2),
				wave: dy(a, 20 - r, r, i)
			};
		});
		return uh(() => K(e.tag, {
			ref: r,
			class: j([
				"v-progress-circular",
				{
					"v-progress-circular--indeterminate": !!e.indeterminate,
					"v-progress-circular--visible": f.value,
					"v-progress-circular--variant-split": e.variant === "split",
					"v-progress-circular--shape-wavy": C.value,
					"v-progress-circular--disable-shrink": e.indeterminate && (e.indeterminate === "disable-shrink" || Df()),
					"v-progress-circular--revealing": ["initial", "pending"].includes(p.value),
					"v-progress-circular--no-transition": e.transition === !1
				},
				i.value,
				a.value,
				s.value,
				e.class
			]),
			style: A([
				o.value,
				c.value,
				{
					"--v-progress-reveal-duration": `${m.value}ms`,
					"--v-progress-circular-transition-duration": _.value
				},
				e.style
			]),
			role: "progressbar",
			"aria-valuemin": "0",
			"aria-valuemax": "100",
			"aria-valuenow": e.indeterminate ? void 0 : h.value
		}, { default: () => [G("svg", {
			style: { transform: `rotate(calc(-90deg + ${S.value}deg))` },
			xmlns: "http://www.w3.org/2000/svg",
			viewBox: `0 0 ${y.value} ${y.value}`
		}, [w.value ? G("g", {
			class: "v-progress-circular__split",
			style: {
				"--v-progress-circular-value": h.value,
				"--v-progress-circular-stroke": Z(b.value),
				"--v-progress-circular-waves": w.value.waves,
				"--v-progress-circular-gap": w.value.gap
			}
		}, [G("path", {
			class: j([
				"v-progress-circular__underlay",
				"v-progress-circular__track",
				l.value
			]),
			style: A(u.value),
			d: w.value.track,
			pathLength: "200",
			"stroke-linecap": w.value.linecap
		}, null), G("path", {
			class: "v-progress-circular__wave",
			style: { d: `path("${w.value.wave}")` },
			d: w.value.wave,
			pathLength: 100 + 100 / w.value.waves,
			"stroke-linecap": w.value.linecap
		}, null)]) : G(V, null, [G("circle", {
			class: j(["v-progress-circular__underlay", l.value]),
			style: A(u.value),
			fill: "transparent",
			cx: "50%",
			cy: "50%",
			r: 20,
			"stroke-width": b.value,
			"stroke-dasharray": n,
			"stroke-dashoffset": 0
		}, null), G("circle", {
			class: "v-progress-circular__overlay",
			fill: "transparent",
			cx: "50%",
			cy: "50%",
			r: 20,
			"stroke-width": b.value,
			"stroke-dasharray": n,
			"stroke-dashoffset": x.value,
			"stroke-linecap": e.rounded ? "round" : void 0
		}, null)])]), t.default && G("div", { class: "v-progress-circular__content" }, [t.default({ value: h.value })])] })), {};
	}
}), yy = Q({
	chunkCount: {
		type: [Number, String],
		default: null
	},
	chunkWidth: {
		type: [Number, String],
		default: null
	},
	chunkGap: {
		type: [Number, String],
		default: 4
	},
	variant: {
		type: String,
		default: void 0,
		validator: (e) => ["split"].includes(e)
	}
}, "chunks");
function by(e, t, n, r, i) {
	let a = /* @__PURE__ */ L(() => e.variant === "split"), o = /* @__PURE__ */ L(() => a.value ? 2 : Number(e.chunkCount) || 0), s = /* @__PURE__ */ L(() => !a.value && (!!o.value || !!e.chunkWidth)), c = X(() => {
		let n = I(t);
		return n ? o.value ? (n - Number(e.chunkGap) * (o.value - 1)) / o.value : Number(e.chunkWidth) : 0;
	}), l = /* @__PURE__ */ L(() => Number(e.chunkGap)), u = X(() => {
		if (!s.value) return {};
		let e = Z(l.value), t = Z(c.value);
		return {
			maskRepeat: "repeat-x",
			maskImage: `linear-gradient(90deg, #000, #000 ${t}, transparent ${t}, transparent)`,
			maskSize: `calc(${t} + ${e}) 100%`
		};
	}), d = X(() => {
		if (!a.value) return;
		let e = Z(l.value / 2), t = I(i) ? "right" : "left", o = I(n);
		if (o >= 100) return;
		let s = I(r), c = o > 0, u = s > o && s < 100;
		if (!c && !u) return;
		let d = Z(o, "%"), f = Z(s, "%"), p = u ? f : d;
		return {
			bar: c ? { width: `calc(${d} - ${e})` } : void 0,
			buffer: u ? {
				[t]: c ? `calc(${d} + ${e})` : 0,
				width: c ? `calc(${f} - ${d} - ${Z(l.value)})` : `calc(${f} - ${e})`
			} : void 0,
			background: {
				[t]: `calc(${p} + ${e})`,
				width: `calc(100% - ${p} - ${e})`
			}
		};
	});
	function f(e) {
		if (a.value) return e;
		let n = I(t);
		if (!n) return e;
		let r = 100 * l.value / n, i = 100 * (c.value + l.value) / n;
		return Yf(Math.floor((e + r) / i + 1e-9) * i - r / 2, 0, 100);
	}
	return {
		hasChunks: /* @__PURE__ */ L(() => s.value || a.value),
		isSplit: a,
		chunkCount: o,
		chunksMaskStyles: u,
		splitStyles: d,
		snapValueToChunk: f
	};
}
function xy(e, { containerWidth: t, value: n, isActive: r, duration: i }) {
	let a = /* @__PURE__ */ L(() => e.shape === "wavy"), o = X(() => {
		let n = I(t);
		if (!a.value || !n) return;
		let r = parseFloat(e.height), i = e.indeterminate ? 20 : 40, o = r / 2 + 3, s = r / 2, c = Math.max(n - s, s + 1), l = c - s;
		return {
			width: n,
			stroke: r,
			wavelength: i,
			center: o,
			start: s,
			end: c,
			offset: i / l * 100,
			gap: (parseFloat(e.chunkGap) + r) / l * 100,
			track: `M ${s} ${o} H ${c}`,
			wave: e.indeterminate ? uy(s - i, c, o, 3, i) : ""
		};
	}), s = /* @__PURE__ */ P(), c = /* @__PURE__ */ P(), l = /* @__PURE__ */ L(() => a.value && !e.indeterminate && I(r) && !!s.value), u = I(n), d = 0, f = +!!ly(u), p = 0, m = 0, h = 0, g = -1;
	function _() {
		if (!o.value || !s.value || !c.value) return;
		let { start: e, end: t, center: n, wavelength: r } = o.value, i = e + (t - e) * u / 100, a = f * f * (3 - 2 * f);
		c.value.setAttribute("d", uy(e, i, n, 3 * a, r, p)), s.value.style.setProperty("--v-progress-linear-value", String(u));
	}
	function v(e) {
		let t = h ? Math.min(e - h, 100) / 1e3 : 0;
		h = e;
		let r = I(n), i = 4e3 / m;
		if (!Number.isFinite(i)) u = r, d = 0;
		else {
			let e = u - r, n = Math.exp(-i * t), a = d + i * e;
			u = r + (e + a * t) * n, d = (d - i * a * t) * n, Math.abs(u - r) < .01 && Math.abs(d) < .01 && (u = r, d = 0);
		}
		let a = +!!ly(u);
		f = a > f ? Math.min(f + t * 2, 1) : Math.max(f - t * 2, 0);
		let s = Df(), c = o.value?.wavelength ?? 40;
		s || (p = (p - t * c) % c), _();
		let y = u === r && f === a;
		g = l.value && (!y || !s && f) ? requestAnimationFrame(v) : -1;
	}
	return z([l, () => I(n)], () => {
		l.value && (m = i(), !(g >= 0) && (h = 0, g = requestAnimationFrame(v)));
	}, {
		immediate: !0,
		flush: "post"
	}), z([s, o], _, { flush: "post" }), Fe(() => cancelAnimationFrame(g)), {
		geometry: o,
		svgEl: s,
		waveEl: c
	};
}
// node_modules/vuetify/lib/components/VProgressLinear/VProgressLinear.js
var Sy = Q({
	absolute: Boolean,
	active: {
		type: Boolean,
		default: !0
	},
	bgColor: String,
	bgOpacity: [Number, String],
	bufferValue: {
		type: [Number, String],
		default: 0
	},
	bufferColor: String,
	bufferOpacity: [Number, String],
	clickable: Boolean,
	color: String,
	height: {
		type: [Number, String],
		default: 4
	},
	indeterminate: Boolean,
	max: {
		type: [Number, String],
		default: 100
	},
	modelValue: {
		type: [Number, String],
		default: 0
	},
	opacity: [Number, String],
	reverse: Boolean,
	shape: {
		type: String,
		default: "flat",
		validator: (e) => ["flat", "wavy"].includes(e)
	},
	stopIndicator: {
		type: Boolean,
		default: void 0
	},
	stream: Boolean,
	striped: Boolean,
	roundedBar: Boolean,
	transition: {
		type: [Boolean, Object],
		default: void 0
	},
	...yy(),
	...Fm(),
	...Ov({ location: "top" }),
	...fy(),
	...mv(),
	...F_(),
	...a_()
}, "VProgressLinear"), Cy = $()({
	name: "VProgressLinear",
	props: Sy(),
	emits: { "update:modelValue": (e) => !0 },
	setup(e, { slots: t }) {
		let n = /* @__PURE__ */ P(), r = wh(e, "modelValue"), { isRtl: i, rtlClasses: a } = Hh(), { themeClasses: o } = __(e), { locationStyles: s } = kv(e), { textColorClasses: c, textColorStyles: l } = ov(() => e.color), { backgroundColorClasses: u, backgroundColorStyles: d } = sv(() => e.bgColor || e.color), { backgroundColorClasses: f, backgroundColorStyles: p } = sv(() => e.bufferColor || e.bgColor || e.color), { backgroundColorClasses: m, backgroundColorStyles: h } = sv(() => e.color), { textColorClasses: g, textColorStyles: _ } = ov(() => e.bgColor), { roundedClasses: v, roundedStyles: y } = hv(e), { isIntersecting: b } = ff(n), { state: x, duration: S } = py(e), C = X(() => parseFloat(e.max)), w = X(() => Z(e.height)), T = X(() => Yf(parseFloat(e.bufferValue) / C.value * 100, 0, 100)), E = X(() => x.value === "initial" ? 0 : Yf(parseFloat(r.value) / C.value * 100, 0, 100)), D = X(() => i.value !== e.reverse), ee = X(() => e.transition === !1 ? void 0 : Z(/* @__PURE__ */ Uu(e.transition) ? e.transition.duration : void 0, "ms")), te = /* @__PURE__ */ L(() => /* @__PURE__ */ qu(e.bgOpacity) ? void 0 : parseFloat(e.bgOpacity)), ne = /* @__PURE__ */ L(() => e.shape === "wavy"), O = /* @__PURE__ */ L(() => !e.indeterminate && (ne.value ? e.stopIndicator !== !1 : e.variant === "split" && e.stopIndicator === !0)), re = X(() => e.indeterminate ? "fade-transition" : "slide-x-transition"), k = /* @__PURE__ */ P(0), { hasChunks: ie, splitStyles: ae, chunksMaskStyles: oe, snapValueToChunk: se } = by(e, k, E, T, D);
		Ch(() => ie.value || ne.value, () => {
			cf(n, (e) => {
				k.value = e[0].contentRect.width;
			});
		});
		let ce = X(() => ie.value ? se(T.value) : T.value), le = X(() => ie.value ? se(E.value) : E.value), { geometry: ue, svgEl: de, waveEl: fe } = xy(e, {
			containerWidth: k,
			value: E,
			isActive: () => e.active && b.value,
			duration: () => {
				if (x.value === "pending") return S.value;
				let e = getComputedStyle(n.value).getPropertyValue("--v-progress-linear-transition-duration").trim();
				return parseFloat(e) * (e.endsWith("ms") ? 1 : 1e3);
			}
		});
		function pe(e) {
			if (!n.value) return;
			let { left: t, right: i, width: a } = n.value.getBoundingClientRect(), o = D.value ? a - e.clientX + (i - a) : e.clientX - t;
			r.value = Math.round(o / a * C.value);
		}
		function me() {
			return G("div", {
				class: j(["v-progress-linear__background", u.value]),
				style: A([
					d.value,
					{
						opacity: te.value,
						width: e.stream ? 0 : void 0
					},
					e.indeterminate ? {} : ae.value?.background
				])
			}, null);
		}
		function he() {
			if (!ue.value) return null;
			let { width: t, stroke: n, wavelength: r, center: i, end: a, gap: o, track: s, wave: u, offset: d } = ue.value;
			function f() {
				return G("path", {
					class: j(["v-progress-linear__track", g.value]),
					style: A([_.value, { opacity: te.value }]),
					d: s,
					pathLength: "100"
				}, null);
			}
			function p(e) {
				return G("path", {
					class: j(["v-progress-linear__wave", e]),
					d: u,
					pathLength: 100 + d
				}, null);
			}
			return G("svg", {
				ref: de,
				class: j([
					"v-progress-linear__wavy",
					{ "v-progress-linear__wavy--indeterminate": e.indeterminate },
					c.value
				]),
				style: A([l.value, {
					"--v-progress-linear-stroke": Z(n),
					"--v-progress-linear-wavelength": Z(r),
					"--v-progress-linear-wave-offset": d,
					"--v-progress-linear-wave-gap": o
				}]),
				viewBox: `0 0 ${t} ${i * 2}`
			}, [e.indeterminate ? G(V, null, [
				f(),
				f(),
				f(),
				p("long"),
				p("short")
			]) : G(V, null, [
				f(),
				O.value && G("circle", {
					class: "v-progress-linear__stop",
					cx: a,
					cy: i
				}, null),
				G("path", {
					ref: fe,
					class: "v-progress-linear__wave"
				}, null)
			])]);
		}
		return uh(() => K(e.tag, {
			ref: n,
			class: j([
				"v-progress-linear",
				{
					"v-progress-linear--absolute": e.absolute,
					"v-progress-linear--active": e.active && b.value,
					"v-progress-linear--reverse": D.value,
					"v-progress-linear--rounded": e.rounded,
					"v-progress-linear--rounded-bar": e.roundedBar,
					"v-progress-linear--striped": e.striped,
					"v-progress-linear--clickable": e.clickable,
					"v-progress-linear--no-transition": e.transition === !1,
					"v-progress-linear--revealing": ["initial", "pending"].includes(x.value),
					"v-progress-linear--variant-split": e.variant === "split",
					"v-progress-linear--shape-wavy": ne.value
				},
				v.value,
				o.value,
				a.value,
				e.class
			]),
			style: A([
				{
					bottom: e.location === "bottom" ? 0 : void 0,
					top: e.location === "top" ? 0 : void 0,
					height: e.active ? ne.value ? Z(parseFloat(e.height) + 6) : w.value : 0,
					"--v-progress-linear-height": w.value,
					"--v-progress-linear-transition-duration": ee.value,
					"--v-progress-reveal-duration": `${S.value}ms`,
					"--v-progress-chunk-gap": Z(e.chunkGap),
					...e.absolute ? s.value : {}
				},
				ne.value ? void 0 : oe.value,
				y.value,
				e.style
			]),
			role: "progressbar",
			"aria-hidden": e.active ? "false" : "true",
			"aria-valuemin": "0",
			"aria-valuemax": e.max,
			"aria-valuenow": e.indeterminate ? void 0 : Math.min(parseFloat(r.value), C.value),
			onClick: e.clickable && pe
		}, { default: () => [ne.value ? he() : G(V, null, [
			e.stream && G("div", {
				key: "stream",
				class: j(["v-progress-linear__stream", c.value]),
				style: {
					...l.value,
					[D.value ? "left" : "right"]: `calc(${w.value} * -1)`,
					borderTop: `calc(${w.value} / 2) dotted`,
					opacity: e.bufferOpacity == null ? void 0 : parseFloat(e.bufferOpacity),
					top: `calc(50% - ${w.value} / 4)`,
					width: Z(100 - T.value, "%"),
					"--v-progress-linear-stream-to": `calc(${w.value} * ${D.value ? 1 : -1})`
				}
			}, null),
			(e.variant !== "split" || !e.indeterminate) && me(),
			G("div", {
				class: j(["v-progress-linear__buffer", f.value]),
				style: A([
					p.value,
					{
						opacity: e.bufferOpacity == null ? void 0 : parseFloat(e.bufferOpacity),
						width: Z(ce.value, "%")
					},
					ae.value?.buffer
				])
			}, null),
			O.value && G("div", {
				class: j(["v-progress-linear__stop", m.value]),
				style: A(h.value)
			}, null),
			K(wc, { name: re.value }, { default: () => [e.indeterminate ? G("div", { class: "v-progress-linear__indeterminate" }, [e.variant === "split" && G(V, null, [
				me(),
				me(),
				me()
			]), ["long", "short"].map((e) => G("div", {
				key: e,
				class: j([
					"v-progress-linear__indeterminate",
					e,
					m.value
				]),
				style: A(h.value)
			}, null))]) : G("div", {
				class: j(["v-progress-linear__determinate", m.value]),
				style: A([
					h.value,
					{ width: Z(le.value, "%") },
					ae.value?.bar
				])
			}, null)] })
		]), t.default && G("div", { class: "v-progress-linear__content" }, [t.default({
			value: E.value,
			buffer: T.value
		})])] })), {};
	}
}), wy = Q({ loading: [Boolean, String] }, "loader");
function Ty(e, t = Lm()) {
	return { loaderClasses: /* @__PURE__ */ L(() => ({ [`${t}--loading`]: e.loading })) };
}
function Ey(e, { slots: t }) {
	return G("div", { class: j(`${e.name}__loader`) }, [t.default?.({
		color: e.color,
		isActive: e.active
	}) || K(Cy, {
		absolute: e.absolute,
		active: e.active,
		color: e.color,
		height: "2",
		indeterminate: !0
	}, null)]);
}
// node_modules/vuetify/lib/composables/position.js
var Dy = [
	"static",
	"relative",
	"fixed",
	"absolute",
	"sticky"
], Oy = Q({ position: {
	type: String,
	validator: /* istanbul ignore next */ (e) => Dy.includes(e)
} }, "position");
function ky(e, t = Lm()) {
	return { positionClasses: /* @__PURE__ */ L(() => e.position ? `${t}--${e.position}` : void 0) };
}
// node_modules/vuetify/lib/composables/router.js
function Ay() {
	let e = Im("useRoute");
	return X(() => e?.proxy?.$route);
}
function jy() {
	return Im("useRouter")?.proxy?.$router;
}
function My(e, t) {
	let n = ua("RouterLink"), r = /* @__PURE__ */ L(() => !!(e.href || e.to)), i = X(() => r?.value || up(t, "click") || up(e, "click"));
	if (/* @__PURE__ */ Bu(n) || !("useLink" in n)) {
		let t = /* @__PURE__ */ L(() => e.href);
		return {
			isLink: r,
			isRouterLink: /* @__PURE__ */ L(() => !1),
			isClickable: i,
			href: t,
			linkProps: /* @__PURE__ */ Zt({ href: t }),
			route: /* @__PURE__ */ L(() => void 0),
			navigate: /* @__PURE__ */ L(() => void 0)
		};
	}
	let a = n.useLink({
		to: /* @__PURE__ */ L(() => e.to || ""),
		replace: /* @__PURE__ */ L(() => e.replace)
	}), o = X(() => e.to ? a : void 0), s = Ay(), c = X(() => o.value ? s.value && s.value.matched.length === 0 && s.value.name == null ? o.value.isExactActive?.value ?? !1 : e.exact ? s.value ? o.value.isExactActive?.value && Qm(o.value.route.value.query, s.value.query) : o.value.isExactActive?.value ?? !1 : o.value.isActive?.value ?? !1 : !1), l = X(() => e.to ? o.value?.route.value.href : e.href);
	return {
		isLink: r,
		isRouterLink: /* @__PURE__ */ L(() => !!e.to),
		isClickable: i,
		isActive: c,
		route: /* @__PURE__ */ L(() => o.value?.route.value),
		navigate: /* @__PURE__ */ L(() => o.value?.navigate),
		href: l,
		linkProps: /* @__PURE__ */ Zt({
			href: l,
			"aria-current": /* @__PURE__ */ L(() => c.value ? "page" : void 0),
			"aria-disabled": /* @__PURE__ */ L(() => e.disabled && r.value ? "true" : void 0),
			tabindex: /* @__PURE__ */ L(() => e.disabled && r.value ? "-1" : void 0)
		})
	};
}
var Ny = Q({
	href: String,
	replace: Boolean,
	to: [String, Object],
	exact: Boolean
}, "router"), Py = !1;
function Fy(e, t) {
	let n = !1, r = !1, i, a;
	Cf && e?.beforeEach && (Zn(() => {
		r || (window.addEventListener("popstate", o), i = e.beforeEach(() => Py ? n ? t() : void 0 : (Py = !0, new Promise((e) => {
			setTimeout(() => e(n ? t() : void 0));
		}))), a = e?.afterEach(() => {
			Py = !1;
		}));
	}), Fe(() => {
		r = !0, window.removeEventListener("popstate", o), i?.(), a?.();
	}));
	function o(e) {
		e.state?.replaced || (n = !0, setTimeout(() => n = !1));
	}
}
// node_modules/vuetify/lib/composables/selectLink.js
function Iy(e, t) {
	z(() => e.isActive?.value, (n) => {
		e.isLink.value && /* @__PURE__ */ Hu(n) && t && Zn(() => {
			t(n);
		});
	}, { immediate: !0 });
}
// node_modules/vuetify/lib/directives/ripple/index.js
var Ly = Symbol("rippleStop"), Ry = 80;
function zy(e, t) {
	e.style.transform = t, e.style.webkitTransform = t;
}
function By(e) {
	return e.constructor.name === "TouchEvent";
}
function Vy(e) {
	return e.constructor.name === "KeyboardEvent";
}
var Hy = (e, t, n = {}) => {
	let r = 0, i = 0;
	if (!Vy(e)) {
		let n = new Fp(t), a = By(e) ? e.touches[e.touches.length - 1] : e, o = Lp([a.clientX, a.clientY]);
		r = o.x - n.left, i = o.y - n.top;
	}
	let a = 0, o = .3;
	t._ripple?.circle ? (o = .15, a = t.clientWidth / 2, a = n.center ? a : a + Math.sqrt((r - a) ** 2 + (i - a) ** 2) / 4) : a = Math.sqrt(t.clientWidth ** 2 + t.clientHeight ** 2) / 2;
	let s = `${(t.clientWidth - a * 2) / 2}px`, c = `${(t.clientHeight - a * 2) / 2}px`, l = n.center ? s : `${r - a}px`, u = n.center ? c : `${i - a}px`;
	return {
		radius: a,
		scale: o,
		x: l,
		y: u,
		centerX: s,
		centerY: c
	};
}, Uy = {
	show(e, t, n = {}) {
		if (!t?._ripple?.enabled) return;
		let r = document.createElement("span"), i = document.createElement("span");
		r.appendChild(i), r.className = "v-ripple__container", n.class && (r.className += ` ${n.class}`);
		let { radius: a, scale: o, x: s, y: c, centerX: l, centerY: u } = Hy(e, t, n), d = `${a * 2}px`;
		i.className = "v-ripple__animation", i.style.width = d, i.style.height = d, t.appendChild(r);
		let f = window.getComputedStyle(t);
		f && f.position === "static" && (t.style.position = "relative", t.dataset.previousPosition = "static"), i.classList.add("v-ripple__animation--enter"), i.classList.add("v-ripple__animation--visible"), zy(i, `translate(${s}, ${c}) scale3d(${o},${o},${o})`), i.dataset.activated = String(performance.now()), requestAnimationFrame(() => {
			requestAnimationFrame(() => {
				i.classList.remove("v-ripple__animation--enter"), i.classList.add("v-ripple__animation--in"), zy(i, `translate(${l}, ${u}) scale3d(1,1,1)`);
			});
		});
	},
	hide(e) {
		if (!e?._ripple?.enabled) return;
		let t = e.getElementsByClassName("v-ripple__animation");
		if (t.length === 0) return;
		let n = Array.from(t).findLast((e) => !e.dataset.isHiding);
		if (n) n.dataset.isHiding = "true";
		else return;
		let r = performance.now() - Number(n.dataset.activated), i = Math.max(250 - r, 0);
		setTimeout(() => {
			n.classList.remove("v-ripple__animation--in"), n.classList.add("v-ripple__animation--out"), setTimeout(() => {
				e.getElementsByClassName("v-ripple__animation").length === 1 && e.dataset.previousPosition && (e.style.position = e.dataset.previousPosition, delete e.dataset.previousPosition), n.parentNode?.parentNode === e && e.removeChild(n.parentNode);
			}, 300);
		}, i);
	}
};
function Wy(e) {
	return e === void 0 || !!e;
}
function Gy(e) {
	let t = {}, n = e.currentTarget;
	if (!(!n?._ripple || n._ripple.touched || e[Ly])) {
		if (e[Ly] = !0, By(e)) n._ripple.touched = !0, n._ripple.isTouch = !0;
		else if (n._ripple.isTouch) return;
		if (t.center = n._ripple.centered || Vy(e), n._ripple.class && (t.class = n._ripple.class), By(e)) {
			if (n._ripple.showTimerCommit) return;
			n._ripple.showTimerCommit = () => {
				Uy.show(e, n, t);
			}, n._ripple.showTimer = window.setTimeout(() => {
				n?._ripple?.showTimerCommit && (n._ripple.showTimerCommit(), n._ripple.showTimerCommit = null);
			}, Ry);
		} else Uy.show(e, n, t);
	}
}
function Ky(e) {
	e[Ly] = !0;
}
function qy(e) {
	let t = e.currentTarget;
	t?._ripple && (window.clearTimeout(t._ripple.showTimer), e.type === "touchend" && t._ripple.showTimerCommit ? (t._ripple.showTimerCommit(), t._ripple.showTimerCommit = null, t._ripple.showTimer = window.setTimeout(() => {
		qy(e);
	})) : (window.setTimeout(() => {
		t._ripple && (t._ripple.touched = !1);
	}), Uy.hide(t)));
}
function Jy(e) {
	let t = e.currentTarget;
	t?._ripple && (t._ripple.showTimerCommit && (t._ripple.showTimerCommit = null), window.clearTimeout(t._ripple.showTimer));
}
var Yy = !1;
function Xy(e, t) {
	!Yy && t.includes(e.key) && (Yy = !0, Gy(e));
}
function Zy(e) {
	Yy = !1, qy(e);
}
function Qy(e) {
	Yy && (Yy = !1, qy(e));
}
function $y(e, t, n) {
	let { value: r, modifiers: i } = t, a = Wy(r);
	a || Uy.hide(e), e._ripple = e._ripple ?? {}, e._ripple.enabled = a, e._ripple.centered = i.center, e._ripple.circle = i.circle;
	let o = /* @__PURE__ */ Uu(r) ? r : {};
	o.class && (e._ripple.class = o.class);
	let s = o.keys ?? ["Enter", "Space"];
	if (e._ripple.keyDownHandler = (e) => Xy(e, s), a && !n) {
		if (i.stop) {
			e.addEventListener("touchstart", Ky, { passive: !0 }), e.addEventListener("mousedown", Ky);
			return;
		}
		e.addEventListener("touchstart", Gy, { passive: !0 }), e.addEventListener("touchend", qy, { passive: !0 }), e.addEventListener("touchmove", Jy, { passive: !0 }), e.addEventListener("touchcancel", qy), e.addEventListener("mousedown", Gy), e.addEventListener("mouseup", qy), e.addEventListener("mouseleave", qy), e.addEventListener("keydown", e._ripple.keyDownHandler), e.addEventListener("keyup", Zy), e.addEventListener("blur", Qy), e.addEventListener("dragstart", qy, { passive: !0 });
	} else !a && n && eb(e);
}
function eb(e) {
	e.removeEventListener("touchstart", Ky), e.removeEventListener("mousedown", Ky), e.removeEventListener("touchstart", Gy), e.removeEventListener("touchend", qy), e.removeEventListener("touchmove", Jy), e.removeEventListener("touchcancel", qy), e.removeEventListener("mousedown", Gy), e.removeEventListener("mouseup", qy), e.removeEventListener("mouseleave", qy), e._ripple?.keyDownHandler && e.removeEventListener("keydown", e._ripple.keyDownHandler), e.removeEventListener("keyup", Zy), e.removeEventListener("blur", Qy), e.removeEventListener("dragstart", qy);
}
function tb(e, t) {
	$y(e, t, !1);
}
function nb(e) {
	eb(e), delete e._ripple;
}
function rb(e, t) {
	t.value !== t.oldValue && $y(e, t, Wy(t.oldValue));
}
var ib = {
	mounted: tb,
	unmounted: nb,
	updated: rb
}, ab = Q({
	active: {
		type: Boolean,
		default: void 0
	},
	activeColor: String,
	baseColor: String,
	symbol: {
		type: null,
		default: ry
	},
	flat: Boolean,
	icon: [
		Boolean,
		String,
		Function,
		Object
	],
	prependIcon: fh,
	appendIcon: fh,
	block: Boolean,
	readonly: Boolean,
	slim: Boolean,
	stacked: Boolean,
	spaced: String,
	ripple: {
		type: [Boolean, Object],
		default: !0
	},
	text: {
		type: [
			String,
			Number,
			Boolean
		],
		default: void 0
	},
	...Cv(),
	...Fm(),
	...zv(),
	...ev(),
	...Tv(),
	...Zv(),
	...wy(),
	...Ov(),
	...Oy(),
	...mv(),
	...Ny(),
	...Hv(),
	...F_({ tag: "button" }),
	...a_(),
	...Kv({ variant: "elevated" })
}, "VBtn"), ob = $()({
	name: "VBtn",
	props: ab(),
	emits: { "group:selected": (e) => !0 },
	setup(e, { attrs: t, slots: n }) {
		let { themeClasses: r } = __(e), { borderClasses: i } = wv(e), { densityClasses: a } = Bv(e), { dimensionStyles: o } = tv(e), { elevationClasses: s } = Ev(e), { loaderClasses: c } = Ty(e), { locationStyles: l } = kv(e), { positionClasses: u } = ky(e), { roundedClasses: d, roundedStyles: f } = hv(e), { sizeClasses: p, sizeStyles: m } = Uv(e), h = Qv(e, e.symbol, !1), g = My(e, t), _ = X(() => e.active === void 0 ? g.isRouterLink.value ? g.isActive?.value : h?.isSelected.value : e.active), v = /* @__PURE__ */ L(() => _.value ? e.activeColor ?? e.color : e.color), { colorClasses: y, colorStyles: b, variantClasses: x } = qv(X(() => ({
			color: h?.isSelected.value && (!g.isLink.value || g.isActive?.value) || !h || g.isActive?.value ? v.value ?? e.baseColor : e.baseColor,
			variant: e.variant
		}))), S = X(() => h?.disabled.value || e.disabled), C = /* @__PURE__ */ L(() => e.variant === "elevated" && !(e.disabled || e.flat || e.border)), w = X(() => {
			if (e.value !== void 0 && typeof e.value != "symbol") return Object(e.value) === e.value ? JSON.stringify(e.value, null, 0) : e.value;
		});
		function T(e) {
			S.value || g.isLink.value && (e.metaKey || e.ctrlKey || e.shiftKey || e.button !== 0 || t.target === "_blank") || (g.isRouterLink.value ? g.navigate.value?.(e) : h?.toggle());
		}
		return Iy(g, h?.select), uh(() => {
			let t = g.isLink.value ? "a" : e.tag, v = !!(e.prependIcon || n.prepend), E = !!(e.appendIcon || n.append), D = !!(e.icon && e.icon !== !0);
			return _r(K(t, Y(g.linkProps, {
				type: t === "a" ? void 0 : "button",
				class: [
					"v-btn",
					h?.selectedClass.value,
					{
						"v-btn--active": _.value,
						"v-btn--block": e.block,
						"v-btn--disabled": S.value,
						"v-btn--elevated": C.value,
						"v-btn--flat": e.flat,
						"v-btn--icon": !!e.icon,
						"v-btn--loading": e.loading,
						"v-btn--readonly": e.readonly,
						"v-btn--slim": e.slim,
						"v-btn--stacked": e.stacked
					},
					e.spaced ? ["v-btn--spaced", `v-btn--spaced-${e.spaced}`] : [],
					r.value,
					i.value,
					y.value,
					a.value,
					s.value,
					c.value,
					u.value,
					d.value,
					p.value,
					x.value,
					e.class
				],
				style: [
					b.value,
					o.value,
					l.value,
					m.value,
					f.value,
					e.style
				],
				"aria-busy": e.loading ? !0 : void 0,
				disabled: S.value && t !== "a" || void 0,
				tabindex: e.loading || e.readonly ? -1 : void 0,
				onClick: T,
				value: t === "a" ? void 0 : w.value
			}), { default: () => [
				Gv(!0, "v-btn"),
				!e.icon && v && G("span", {
					key: "prepend",
					class: "v-btn__prepend"
				}, [n.prepend ? K($_, {
					key: "prepend-defaults",
					disabled: !e.prependIcon,
					defaults: { VIcon: { icon: e.prependIcon } }
				}, n.prepend) : K(sy, {
					key: "prepend-icon",
					icon: e.prependIcon
				}, null)]),
				G("span", {
					class: "v-btn__content",
					"data-no-activator": ""
				}, [!n.default && D ? K(sy, {
					key: "content-icon",
					icon: e.icon
				}, null) : K($_, {
					key: "content-defaults",
					disabled: !D,
					defaults: { VIcon: { icon: e.icon } }
				}, { default: () => [n.default?.() ?? M(e.text)] })]),
				!e.icon && E && G("span", {
					key: "append",
					class: "v-btn__append"
				}, [n.append ? K($_, {
					key: "append-defaults",
					disabled: !e.appendIcon,
					defaults: { VIcon: { icon: e.appendIcon } }
				}, n.append) : K(sy, {
					key: "append-icon",
					icon: e.appendIcon
				}, null)]),
				!!e.loading && G("span", {
					key: "loader",
					class: "v-btn__loader"
				}, [n.loader?.() ?? K(vy, {
					color: /* @__PURE__ */ Hu(e.loading) ? void 0 : e.loading,
					indeterminate: !0,
					width: "2"
				}, null)])
			] }), [[
				ib,
				!S.value && e.ripple,
				"",
				{ center: !!e.icon }
			]]);
		}), { group: h };
	}
}), sb = Ym("v-alert-title");
// node_modules/vuetify/lib/components/VAlert/autoDismiss.js
function cb(e, t) {
	let n = /* @__PURE__ */ N(), r = /* @__PURE__ */ P(!1), i = /* @__PURE__ */ P(!1), { isIntersecting: a } = ff(n), o = uf(() => e.value = !1, { duration: t }), s = /* @__PURE__ */ L(() => e.value && a.value && !r.value && !i.value), c = /* @__PURE__ */ L(() => I(t) > 0 ? o.remaining.value / I(t) * 100 : 100);
	return z([s, () => I(t)], () => s.value ? o.start() : o.stop()), z(e, () => {
		r.value = !1, i.value = !1;
	}), {
		rootEl: n,
		progress: c,
		events: {
			onPointerenter: () => r.value = !0,
			onPointerleave: () => r.value = !1,
			onFocusin: () => i.value = !0,
			onFocusout(e) {
				e.currentTarget.contains(e.relatedTarget) || (i.value = !1);
			}
		}
	};
}
// node_modules/vuetify/lib/composables/iconSizes.js
var lb = Q({
	iconSize: [Number, String],
	iconSizes: {
		type: Array,
		default: () => [
			["x-small", 10],
			["small", 16],
			["default", 24],
			["large", 28],
			["x-large", 32]
		]
	}
}, "iconSize");
function ub(e, t) {
	return { iconSize: X(() => {
		let n = new Map(e.iconSizes), r = e.iconSize ?? t() ?? "default";
		return n.has(r) ? n.get(r) : r;
	}) };
}
// node_modules/vuetify/lib/components/VAlert/VAlert.js
var db = [
	"success",
	"info",
	"warning",
	"error"
], fb = Q({
	border: {
		type: [Boolean, String],
		validator: (e) => /* @__PURE__ */ Hu(e) || [
			"top",
			"end",
			"bottom",
			"start"
		].includes(e)
	},
	borderColor: String,
	closable: Boolean,
	closeIcon: {
		type: fh,
		default: "$close"
	},
	closeLabel: {
		type: String,
		default: "$vuetify.close"
	},
	icon: {
		type: [
			Boolean,
			String,
			Function,
			Object
		],
		default: null
	},
	modelValue: {
		type: Boolean,
		default: !0
	},
	prominent: Boolean,
	title: String,
	text: String,
	timeout: {
		type: [Number, String],
		default: -1
	},
	timer: [Boolean, String],
	type: {
		type: String,
		validator: (e) => db.includes(e)
	},
	...Fm(),
	...zv(),
	...ev(),
	...Tv(),
	...lb(),
	...Ov(),
	...Oy(),
	...mv(),
	...F_(),
	...a_(),
	...gv({ transition: { component: X_ } }),
	...Kv({ variant: "flat" })
}, "VAlert"), pb = $()({
	name: "VAlert",
	props: fb(),
	emits: {
		"click:close": (e) => !0,
		"update:modelValue": (e) => !0
	},
	setup(e, { emit: t, slots: n }) {
		let r = wh(e, "modelValue"), i = /* @__PURE__ */ L(() => {
			if (e.icon !== !1) return e.type ? e.icon ?? `$${e.type}` : e.icon;
		}), { iconSize: a } = ub(e, () => e.prominent ? 44 : void 0), { themeClasses: o } = __(e), { colorClasses: s, colorStyles: c, variantClasses: l } = qv(() => ({
			color: e.color ?? e.type,
			variant: e.variant
		})), { densityClasses: u } = Bv(e), { dimensionStyles: d } = tv(e), { elevationClasses: f } = Ev(e), { locationStyles: p } = kv(e), { positionClasses: m } = ky(e), { roundedClasses: h, roundedStyles: g } = hv(e), { textColorClasses: _, textColorStyles: v } = ov(() => e.borderColor), { t: y } = zh(), { rootEl: b, progress: x, events: S } = cb(r, () => Number(e.timeout)), C = /* @__PURE__ */ L(() => ({
			"aria-label": y(e.closeLabel),
			onClick(e) {
				r.value = !1, t("click:close", e);
			}
		}));
		return () => {
			let t = !!(n.prepend || i.value), y = !!(n.title || e.title), w = !!(n.close || e.closable), T = !!e.timer && Number(e.timeout) > 0, E = {
				density: e.density,
				icon: i.value,
				size: e.iconSize || e.prominent ? a.value : void 0
			};
			return K(_v, { transition: e.transition }, { default: () => [r.value && K(e.tag, Y({
				ref: b,
				class: [
					"v-alert",
					e.border && {
						"v-alert--border": !!e.border,
						[`v-alert--border-${e.border === !0 ? "start" : e.border}`]: !0
					},
					{ "v-alert--prominent": e.prominent },
					o.value,
					s.value,
					u.value,
					f.value,
					m.value,
					h.value,
					l.value,
					e.class
				],
				style: [
					c.value,
					d.value,
					p.value,
					g.value,
					e.style
				],
				role: "alert"
			}, S), { default: () => [
				Gv(!1, "v-alert"),
				T && e.timer !== "close" && K(Cy, {
					key: "timer",
					class: "v-alert__timer",
					absolute: !0,
					location: e.timer === "bottom" ? "bottom" : "top",
					modelValue: x.value,
					shape: "flat"
				}, null),
				e.border && G("div", {
					key: "border",
					class: j(["v-alert__border", _.value]),
					style: A(v.value)
				}, null),
				t && G("div", {
					key: "prepend",
					class: "v-alert__prepend"
				}, [n.prepend ? K($_, {
					key: "prepend-defaults",
					disabled: !i.value,
					defaults: { VIcon: { ...E } }
				}, n.prepend) : K(sy, Y({ key: "prepend-icon" }, E), null)]),
				G("div", { class: "v-alert__content" }, [
					y && K(sb, { key: "title" }, { default: () => [n.title?.() ?? e.title] }),
					n.text?.() ?? e.text,
					n.default?.()
				]),
				n.append && G("div", {
					key: "append",
					class: "v-alert__append"
				}, [n.append()]),
				w && G("div", {
					key: "close",
					class: "v-alert__close"
				}, [n.close ? K($_, {
					key: "close-defaults",
					defaults: { VBtn: {
						icon: e.closeIcon,
						size: "x-small",
						variant: "text"
					} }
				}, { default: () => [n.close?.({
					props: C.value,
					timerProgress: x.value
				})] }) : K(ob, Y({
					key: "close-btn",
					icon: e.closeIcon,
					size: "x-small",
					variant: "text"
				}, C.value), null), T && e.timer === "close" && K(vy, {
					key: "timer",
					class: "v-alert__timer v-alert__timer--close",
					modelValue: x.value,
					shape: "flat",
					width: 2
				}, null)])
			] })] });
		};
	}
}), mb = Q({
	withBackground: Boolean,
	...Fm(),
	...a_(),
	...F_()
}, "VThemeProvider"), hb = $()({
	name: "VThemeProvider",
	props: mb(),
	setup(e, { slots: t }) {
		let { themeClasses: n } = __(e);
		return () => e.withBackground ? K(e.tag, {
			class: j([
				"v-theme-provider",
				n.value,
				e.class
			]),
			style: A(e.style)
		}, { default: () => [t.default?.()] }) : t.default?.();
	}
}), gb = Q({
	bordered: Boolean,
	color: String,
	content: [Number, String],
	dot: Boolean,
	dotSize: [Number, String],
	floating: Boolean,
	icon: fh,
	inline: Boolean,
	label: {
		type: String,
		default: "$vuetify.badge"
	},
	max: [Number, String],
	modelValue: {
		type: Boolean,
		default: !0
	},
	offsetX: [Number, String],
	offsetY: [Number, String],
	textColor: String,
	...Fm(),
	...Ov({ location: "top end" }),
	...mv(),
	...F_(),
	...a_(),
	...gv({ transition: "scale-rotate-transition" }),
	...ev()
}, "VBadge"), _b = $()({
	name: "VBadge",
	inheritAttrs: !1,
	props: gb(),
	setup(e, t) {
		let { backgroundColorClasses: n, backgroundColorStyles: r } = sv(() => e.color), { roundedClasses: i, roundedStyles: a } = hv(e), { t: o } = zh(), { textColorClasses: s, textColorStyles: c } = ov(() => e.textColor), l = v_(), u = /* @__PURE__ */ L(() => l.isDisabled ? void 0 : `${l.prefix}theme--${e.theme ?? l.name.value}`), { locationStyles: d } = kv(e, !0, (t) => (e.floating ? e.dot ? 2 : 4 : e.dot ? Number(e.dotSize ?? 8) : 12) + (["top", "bottom"].includes(t) ? Number(e.offsetY ?? 0) : ["left", "right"].includes(t) ? Number(e.offsetX ?? 0) : 0)), { dimensionStyles: f } = tv(e);
		return uh(() => {
			let l = Number(e.content), p = !e.max || isNaN(l) ? e.content : l <= Number(e.max) ? l : `${e.max}+`, [m, h] = Vf(t.attrs, [
				"aria-atomic",
				"aria-label",
				"aria-live",
				"role",
				"title"
			]);
			return K(e.tag, Y({ class: [
				"v-badge",
				{
					"v-badge--bordered": e.bordered,
					"v-badge--dot": e.dot,
					"v-badge--floating": e.floating,
					"v-badge--inline": e.inline
				},
				e.class
			] }, h, { style: e.style }), { default: () => [G("div", { class: "v-badge__wrapper" }, [t.slots.default?.(), K(_v, { transition: e.transition }, { default: () => [_r(G("span", Y({
				class: [
					"v-badge__badge",
					u.value,
					n.value,
					i.value,
					s.value
				],
				style: [
					r.value,
					c.value,
					f.value,
					e.inline ? {} : d.value,
					e.dot && e.dotSize ? {
						width: Z(e.dotSize),
						height: Z(e.dotSize)
					} : {},
					a.value
				],
				"aria-atomic": "true",
				"aria-label": o(e.label, l),
				"aria-live": "polite",
				role: "status"
			}, m), [K(hb, { theme: e.theme }, { default: () => [e.dot ? void 0 : t.slots.badge ? t.slots.badge?.() : e.icon ? K(sy, { icon: e.icon }, null) : p] })]), [[Hc, e.modelValue]])] })])] });
		}), {};
	}
}), vb = Q({
	badge: {
		type: [Boolean, Object],
		default: !1
	},
	start: Boolean,
	end: Boolean,
	icon: fh,
	image: String,
	text: String,
	...Cv(),
	...Fm(),
	...zv(),
	...mv(),
	...Hv(),
	...F_(),
	...a_(),
	...Kv({ variant: "flat" })
}, "VAvatar"), yb = $()({
	name: "VAvatar",
	props: vb(),
	setup(e, { slots: t }) {
		let { themeClasses: n } = __(e), { borderClasses: r } = wv(e), { colorClasses: i, colorStyles: a, variantClasses: o } = qv(e), { densityClasses: s } = Bv(e), { roundedClasses: c, roundedStyles: l } = hv(e), { sizeClasses: u, sizeStyles: d } = Uv(e), f = X(() => {
			switch (e.size) {
				case "x-small": return 8;
				case "small": return 10;
				case "large": return 14;
				case "x-large": return 16;
				default: return 12;
			}
		}), p = X(() => {
			let { floating: t } = /* @__PURE__ */ Uu(e.badge) ? e.badge : {};
			return (t ? f.value / 2 : 0) - 1.5;
		}), m = X(() => ({
			bordered: !0,
			dot: !t.badge,
			dotSize: f.value,
			offsetX: p.value,
			offsetY: p.value,
			color: /* @__PURE__ */ Bu(e.badge) ? e.badge : "primary",
			.../* @__PURE__ */ Uu(e.badge) ? e.badge : {}
		}));
		return uh(() => {
			let f = K(e.tag, {
				class: j([
					"v-avatar",
					{
						"v-avatar--start": e.start,
						"v-avatar--end": e.end
					},
					n.value,
					r.value,
					i.value,
					s.value,
					c.value,
					u.value,
					o.value,
					e.class
				]),
				style: A([
					a.value,
					d.value,
					l.value,
					e.style
				])
			}, { default: () => [t.default ? K($_, {
				key: "content-defaults",
				defaults: {
					VImg: {
						cover: !0,
						src: e.image
					},
					VIcon: { icon: e.icon }
				}
			}, { default: () => [t.default()] }) : e.image ? K(Sv, {
				key: "image",
				src: e.image,
				alt: "",
				cover: !0
			}, null) : e.icon ? K(sy, {
				key: "icon",
				icon: e.icon
			}, null) : e.text, Gv(!1, "v-avatar")] });
			return e.badge ? K(_b, m.value, {
				default: () => f,
				badge: t.badge
			}) : f;
		}), {};
	}
}), bb = Q({
	text: String,
	onClick: lp(),
	...Fm(),
	...a_()
}, "VLabel"), xb = $()({
	name: "VLabel",
	props: bb(),
	setup(e, { slots: t }) {
		return uh(() => G("label", {
			class: j([
				"v-label",
				{ "v-label--clickable": !!e.onClick },
				e.class
			]),
			style: A(e.style),
			onClick: e.onClick
		}, [e.text, t.default?.()])), {};
	}
}), Sb = Symbol.for("vuetify:selection-control-group"), Cb = Q({
	color: String,
	disabled: {
		type: Boolean,
		default: null
	},
	defaultsTarget: String,
	error: Boolean,
	id: String,
	inline: Boolean,
	falseIcon: fh,
	trueIcon: fh,
	indeterminateIcon: fh,
	ripple: {
		type: [Boolean, Object],
		default: !0
	},
	multiple: {
		type: Boolean,
		default: null
	},
	name: String,
	readonly: {
		type: Boolean,
		default: null
	},
	modelValue: null,
	type: String,
	valueComparator: {
		type: Function,
		default: Qm
	},
	...Fm(),
	...zv(),
	...a_()
}, "SelectionControlGroup"), wb = Q({ ...Cb({ defaultsTarget: "VSelectionControl" }) }, "VSelectionControlGroup");
$()({
	name: "VSelectionControlGroup",
	props: wb(),
	emits: { "update:modelValue": (e) => !0 },
	setup(e, { slots: t }) {
		let n = wh(e, "modelValue"), r = oi(), i = /* @__PURE__ */ L(() => e.id || `v-selection-control-group-${r}`), a = /* @__PURE__ */ L(() => e.name || i.value), o = /* @__PURE__ */ new Set(), s = /* @__PURE__ */ new Set();
		yr(Sb, {
			modelValue: n,
			forceUpdate: () => {
				o.forEach((e) => e());
			},
			onForceUpdate: (e) => {
				o.add(e), Fe(() => {
					o.delete(e);
				});
			},
			register: (e) => {
				e && (s.add(e), Fe(() => {
					s.delete(e);
				}));
			}
		});
		function c(e) {
			if (!Cf) return;
			let t;
			for (let e of s) {
				let n = e.el();
				if (!n || n.disabled) continue;
				if (!t) {
					t = e;
					continue;
				}
				let r = e.isChecked(), i = t.el();
				(r && !t.isChecked() || r === t.isChecked() && i && i.compareDocumentPosition(n) & Node.DOCUMENT_POSITION_PRECEDING) && (t = e);
			}
			t?.focus(e);
		}
		function l() {
			if (!Cf) return;
			let e = pp();
			if (e) for (let t of s) {
				let n = t.el();
				if (n && n === e) {
					n.blur();
					return;
				}
			}
		}
		return Um({ [e.defaultsTarget]: {
			color: /* @__PURE__ */ L(() => e.color),
			disabled: /* @__PURE__ */ L(() => e.disabled),
			density: /* @__PURE__ */ L(() => e.density),
			error: /* @__PURE__ */ L(() => e.error),
			inline: /* @__PURE__ */ L(() => e.inline),
			modelValue: n,
			multiple: /* @__PURE__ */ L(() => !!e.multiple || e.multiple == null && Array.isArray(n.value)),
			name: a,
			falseIcon: /* @__PURE__ */ L(() => e.falseIcon),
			trueIcon: /* @__PURE__ */ L(() => e.trueIcon),
			readonly: /* @__PURE__ */ L(() => e.readonly),
			ripple: /* @__PURE__ */ L(() => e.ripple),
			type: /* @__PURE__ */ L(() => e.type),
			valueComparator: /* @__PURE__ */ L(() => e.valueComparator)
		} }), uh(() => G("div", {
			class: j([
				"v-selection-control-group",
				{ "v-selection-control-group--inline": e.inline },
				e.class
			]),
			style: A(e.style),
			role: e.type === "radio" ? "radiogroup" : void 0
		}, [t.default?.()])), {
			blur: l,
			focus: c
		};
	}
});
// node_modules/vuetify/lib/components/VSelectionControl/VSelectionControl.js
var Tb = Q({
	indeterminate: Boolean,
	label: String,
	description: String,
	baseColor: String,
	trueValue: null,
	falseValue: null,
	value: null,
	...Fm(),
	...Cb()
}, "VSelectionControl");
function Eb(e) {
	let t = br(Sb, void 0), { densityClasses: n } = Bv(e), r = wh(e, "modelValue"), i = X(() => e.trueValue === void 0 ? e.value === void 0 || e.value : e.trueValue), a = X(() => e.falseValue !== void 0 && e.falseValue), o = X(() => !!e.multiple || e.multiple == null && Array.isArray(r.value)), s = X({
		get() {
			let n = t ? t.modelValue.value : r.value;
			return o.value ? qf(n).some((t) => e.valueComparator(t, i.value)) : e.valueComparator(n, i.value);
		},
		set(n) {
			if (e.readonly) return;
			let s = n ? i.value : a.value, c = s;
			o.value && (c = n ? [...qf(r.value), s] : qf(r.value).filter((t) => !e.valueComparator(t, i.value))), t ? t.modelValue.value = c : r.value = c;
		}
	}), c = X(() => s.value || e.indeterminate), { textColorClasses: l, textColorStyles: u } = ov(() => {
		if (!(e.error || e.disabled)) return c.value ? e.color : e.baseColor;
	}), { backgroundColorClasses: d, backgroundColorStyles: f } = sv(() => c.value && !e.error && !e.disabled ? e.color : e.baseColor);
	return {
		group: t,
		densityClasses: n,
		trueValue: i,
		falseValue: a,
		model: s,
		textColorClasses: l,
		textColorStyles: u,
		backgroundColorClasses: d,
		backgroundColorStyles: f,
		icon: X(() => e.indeterminate ? e.indeterminateIcon : s.value ? e.trueIcon : e.falseIcon)
	};
}
var Db = $()({
	name: "VSelectionControl",
	directives: { vRipple: ib },
	inheritAttrs: !1,
	props: Tb(),
	emits: { "update:modelValue": (e) => !0 },
	setup(e, { attrs: t, slots: n }) {
		let { group: r, densityClasses: i, icon: a, model: o, textColorClasses: s, textColorStyles: c, backgroundColorClasses: l, backgroundColorStyles: u, trueValue: d } = Eb(e), f = oi(), p = /* @__PURE__ */ P(!1), m = /* @__PURE__ */ P(!1), h = /* @__PURE__ */ P(), g = /* @__PURE__ */ L(() => e.id || `input-${f}`), _ = /* @__PURE__ */ L(() => !e.disabled && !e.readonly);
		function v(e) {
			h.value?.focus(e), e?.focusVisible !== void 0 && h.value?.matches(":focus") && (m.value = e.focusVisible);
		}
		function y() {
			h.value?.blur();
		}
		r?.register({
			el: () => h.value,
			focus: v,
			isChecked: () => o.value
		}), r?.onForceUpdate(() => {
			h.value && (h.value.checked = o.value);
		});
		function b(t) {
			e.disabled || (p.value = !0, vp(t.target, ":focus-visible") !== !1 && (m.value = !0));
		}
		function x() {
			p.value = !1, m.value = !1;
		}
		function S(e) {
			e.stopPropagation();
		}
		function C(t) {
			_.value ? (e.readonly && r && Zn(() => r.forceUpdate()), o.value = t.target.checked) : h.value && (h.value.checked = o.value, h.value.indeterminate = e.indeterminate);
		}
		return uh(() => {
			let r = n.label ? n.label({
				label: e.label,
				props: { for: g.value }
			}) : e.label, f = !!(e.description || n.description), _ = `${g.value}-description`, [v, y] = Kf(t), w = G("input", Y({
				ref: h,
				checked: o.value,
				disabled: !!e.disabled,
				id: g.value,
				onBlur: x,
				onFocus: b,
				onInput: C,
				"aria-disabled": !!e.disabled,
				"aria-label": e.label,
				type: e.type,
				value: d.value,
				name: e.name,
				indeterminate: e.indeterminate
			}, y, { "aria-describedby": [f && _, y["aria-describedby"]].filter(Boolean).join(" ") || void 0 }), null), T = r && K(xb, {
				for: g.value,
				onClick: S
			}, { default: () => [r] });
			return G("div", Y({ class: [
				"v-selection-control",
				{
					"v-selection-control--dirty": o.value,
					"v-selection-control--indeterminate": e.indeterminate,
					"v-selection-control--disabled": e.disabled,
					"v-selection-control--error": e.error,
					"v-selection-control--focused": p.value,
					"v-selection-control--focus-visible": m.value,
					"v-selection-control--inline": e.inline,
					"v-selection-control--has-description": f
				},
				i.value,
				e.class
			] }, v, { style: e.style }), [G("div", {
				class: j(["v-selection-control__wrapper", s.value]),
				style: A(c.value)
			}, [n.default?.({
				backgroundColorClasses: l,
				backgroundColorStyles: u
			}), _r(G("div", { class: j(["v-selection-control__input"]) }, [n.input?.({
				model: o,
				textColorClasses: s,
				textColorStyles: c,
				backgroundColorClasses: l,
				backgroundColorStyles: u,
				inputNode: w,
				icon: a.value,
				props: {
					onFocus: b,
					onBlur: x,
					id: g.value
				}
			}) ?? G(V, null, [a.value && K(sy, {
				key: "icon",
				icon: a.value
			}, null), w])]), [[
				ib,
				!e.disabled && !e.readonly && e.ripple,
				null,
				{
					center: !0,
					circle: !0
				}
			]])]), f ? G("div", { class: "v-selection-control__content" }, [T, G("div", {
				id: _,
				class: "v-selection-control__description"
			}, [n.description?.() ?? e.description])]) : T]);
		}), {
			blur: y,
			focus: v,
			isFocused: p,
			input: h
		};
	}
}), Ob = Symbol("Forwarded refs");
function kb(e, t) {
	let n = e;
	for (; n;) {
		let e = Reflect.getOwnPropertyDescriptor(n, t);
		if (e) return e;
		n = Object.getPrototypeOf(n);
	}
}
function Ab(e, ...t) {
	return e[Ob] = t, new Proxy(e, {
		get(e, n) {
			if (Reflect.has(e, n)) return Reflect.get(e, n);
			if (!(/* @__PURE__ */ Yu(n) || n.startsWith("$") || n.startsWith("__"))) {
				for (let e of t) if (e.value && Reflect.has(e.value, n)) {
					let t = Reflect.get(e.value, n);
					return /* @__PURE__ */ zu(t) ? t.bind(e.value) : t;
				}
			}
		},
		has(e, n) {
			if (Reflect.has(e, n)) return !0;
			if (/* @__PURE__ */ Yu(n) || n.startsWith("$") || n.startsWith("__")) return !1;
			for (let e of t) if (e.value && Reflect.has(e.value, n)) return !0;
			return !1;
		},
		set(e, n, r) {
			if (Reflect.has(e, n)) return Reflect.set(e, n, r);
			if (/* @__PURE__ */ Yu(n) || n.startsWith("$") || n.startsWith("__")) return !1;
			for (let e of t) if (e.value && Reflect.has(e.value, n)) return Reflect.set(e.value, n, r);
			return !1;
		},
		getOwnPropertyDescriptor(e, n) {
			let r = Reflect.getOwnPropertyDescriptor(e, n);
			if (r) return r;
			if (!(/* @__PURE__ */ Yu(n) || n.startsWith("$") || n.startsWith("__"))) {
				for (let e of t) {
					if (!e.value) continue;
					let t = kb(e.value, n) ?? ("_" in e.value ? kb(e.value._?.setupState, n) : void 0);
					if (t) return t;
				}
				for (let e of t) {
					let t = e.value && e.value[Ob];
					if (!t) continue;
					let r = t.slice();
					for (; r.length;) {
						let e = r.shift(), t = kb(e.value, n);
						if (t) return t;
						let i = e.value && e.value[Ob];
						i && r.push(...i);
					}
				}
			}
		}
	});
}
// node_modules/vuetify/lib/components/VCheckbox/VCheckboxBtn.js
var jb = Q({ ...Tb({
	falseIcon: "$checkboxOff",
	trueIcon: "$checkboxOn",
	indeterminateIcon: "$checkboxIndeterminate"
}) }, "VCheckboxBtn"), Mb = $()({
	name: "VCheckboxBtn",
	props: jb(),
	emits: {
		"update:modelValue": (e) => !0,
		"update:indeterminate": (e) => !0
	},
	setup(e, { slots: t }) {
		let n = wh(e, "indeterminate"), r = wh(e, "modelValue"), i = /* @__PURE__ */ P();
		function a(e) {
			n.value &&= !1;
		}
		return uh(() => {
			let o = Hf(Db.filterProps(e), ["modelValue"]);
			return K(Db, Y({ ref: i }, o, {
				modelValue: r.value,
				"onUpdate:modelValue": [(e) => r.value = e, a],
				class: ["v-checkbox-btn", e.class],
				style: e.style,
				type: "checkbox",
				indeterminate: n.value
			}), t);
		}), Ab({}, i);
	}
});
// node_modules/vuetify/lib/components/VInput/InputIcon.js
function Nb(e) {
	let { t } = zh();
	function n({ name: n, color: r, ...i }) {
		let a = {
			prepend: "prependAction",
			prependInner: "prependAction",
			append: "appendAction",
			appendInner: "appendAction",
			clear: "clear"
		}[n], o = e[`onClick:${n}`];
		function s(e) {
			(e.key === "Enter" || e.key === " ") && (e.preventDefault(), e.stopPropagation(), dp(o, new PointerEvent("click", e)));
		}
		let c = o && a ? t(`$vuetify.input.${a}`, e.label ?? "") : void 0;
		return K(sy, Y({
			icon: e[`${n}Icon`],
			"aria-label": c,
			onClick: o,
			onKeydown: s,
			color: r
		}, i), null);
	}
	return { InputIcon: n };
}
// node_modules/vuetify/lib/components/VMessages/VMessages.js
var Pb = Q({
	active: Boolean,
	color: String,
	messages: {
		type: [Array, String],
		default: () => []
	},
	...Fm(),
	...gv({ transition: {
		component: Y_,
		leaveAbsolute: !0,
		group: !0
	} })
}, "VMessages"), Fb = $()({
	name: "VMessages",
	props: Pb(),
	setup(e, { slots: t }) {
		let n = X(() => qf(e.messages)), { textColorClasses: r, textColorStyles: i } = ov(() => e.color);
		return uh(() => K(_v, {
			transition: e.transition,
			tag: "div",
			class: j([
				"v-messages",
				r.value,
				e.class
			]),
			style: A([i.value, e.style])
		}, { default: () => [e.active && n.value.map((e, r) => G("div", {
			class: "v-messages__message",
			key: `${r}-${n.value}`
		}, [t.message ? t.message({ message: e }) : e]))] })), {};
	}
}), Ib = Q({
	focused: Boolean,
	"onUpdate:focused": lp()
}, "focus");
function Lb(e, t = Lm()) {
	let n = wh(e, "focused"), r = /* @__PURE__ */ L(() => ({ [`${t}--focused`]: n.value }));
	function i() {
		n.value = !0;
	}
	function a() {
		n.value = !1;
	}
	return {
		focusClasses: r,
		isFocused: n,
		focus: i,
		blur: a
	};
}
// node_modules/vuetify/lib/composables/form.js
var Rb = Symbol.for("vuetify:form");
function zb(e) {
	let t = br(Rb, null);
	return {
		...t,
		isReadonly: X(() => !!(e?.readonly ?? t?.isReadonly.value)),
		isDisabled: X(() => !!(e?.disabled ?? t?.isDisabled.value))
	};
}
// node_modules/vuetify/lib/composables/validation.js
var Bb = Q({
	disabled: {
		type: Boolean,
		default: null
	},
	error: Boolean,
	errorMessages: {
		type: [Array, String],
		default: () => []
	},
	maxErrors: {
		type: [Number, String],
		default: 1
	},
	name: String,
	label: String,
	readonly: {
		type: Boolean,
		default: null
	},
	rules: {
		type: Array,
		default: () => []
	},
	modelValue: null,
	validateOn: String,
	validationValue: null,
	...Ib()
}, "validation");
function Vb(e, t = Lm(), n = oi()) {
	let r = wh(e, "modelValue"), i = X(() => /* @__PURE__ */ Ju(e.validationValue) ? r.value : e.validationValue), a = zb(e), o = k_(() => e.rules), s = /* @__PURE__ */ N([]), c = /* @__PURE__ */ P(!0), l = X(() => !!(qf(r.value === "" ? null : r.value).length || qf(i.value === "" ? null : i.value).length)), u = X(() => e.errorMessages?.length ? qf(e.errorMessages).concat(s.value).slice(0, Math.max(0, Number(e.maxErrors))) : s.value), d = X(() => {
		let t = (e.validateOn ?? a.validateOn?.value) || "input";
		t === "lazy" && (t = "input lazy"), t === "eager" && (t = "input eager");
		let n = new Set(t?.split(" ") ?? []);
		return {
			input: n.has("input"),
			blur: n.has("blur") || n.has("input") || n.has("invalid-input"),
			invalidInput: n.has("invalid-input"),
			lazy: n.has("lazy"),
			eager: n.has("eager")
		};
	}), f = X(() => e.error || e.errorMessages?.length ? !1 : e.rules.length ? c.value ? s.value.length || d.value.lazy ? null : !0 : !s.value.length : !0), p = /* @__PURE__ */ P(!1), m = !1, h = X(() => ({
		[`${t}--error`]: f.value === !1,
		[`${t}--dirty`]: l.value,
		[`${t}--disabled`]: a.isDisabled.value,
		[`${t}--readonly`]: a.isReadonly.value
	})), g = Im("validation"), _ = X(() => e.name ?? F(n));
	Zi(() => {
		a.register?.({
			id: _.value,
			vm: g,
			validate: b,
			reset: v,
			resetValidation: y
		});
	}), ta(() => {
		a.unregister?.(_.value);
	}), Qi(async () => {
		d.value.lazy || await b(!d.value.eager), a.update?.(_.value, f.value, u.value);
	}), Ch(() => d.value.input || d.value.invalidInput && f.value === !1, () => {
		z(i, () => {
			m || b();
		});
	}), Ch(() => d.value.blur, () => {
		z(() => e.focused, (e) => {
			e || b();
		});
	}), z([f, u], () => {
		a.update?.(_.value, f.value, u.value);
	});
	async function v() {
		m = !0, r.value = null, await Zn(), m = !1, await y();
	}
	async function y() {
		c.value = !0, d.value.lazy ? s.value = [] : await b(!d.value.eager);
	}
	async function b(t = !1) {
		let n = [];
		p.value = !0;
		for (let t of o.value) {
			if (n.length >= Number(e.maxErrors ?? 1)) break;
			let r = await (/* @__PURE__ */ zu(t) ? t : () => t)(i.value);
			r !== !0 && (r !== !1 && !/* @__PURE__ */ Bu(r) ? console.warn(`${r} is not a valid value. Rule functions must return boolean true or a string.`) : n.push(r || ""));
		}
		return s.value = n, p.value = !1, c.value = t, s.value;
	}
	return {
		errorMessages: u,
		isDirty: l,
		isDisabled: a.isDisabled,
		isReadonly: a.isReadonly,
		isPristine: c,
		isValid: f,
		isValidating: p,
		reset: v,
		resetValidation: y,
		validate: b,
		validationClasses: h
	};
}
// node_modules/vuetify/lib/components/VInput/VInput.js
var Hb = Q({
	id: String,
	appendIcon: fh,
	baseColor: String,
	centerAffix: {
		type: Boolean,
		default: !0
	},
	color: String,
	glow: Boolean,
	iconColor: [Boolean, String],
	prependIcon: fh,
	detailsActive: {
		type: Boolean,
		default: null
	},
	hideDetails: [Boolean, String],
	hideSpinButtons: Boolean,
	hint: String,
	indentDetails: {
		type: Boolean,
		default: null
	},
	persistentHint: Boolean,
	messages: {
		type: [Array, String],
		default: () => []
	},
	direction: {
		type: String,
		default: "horizontal",
		validator: (e) => ["horizontal", "vertical"].includes(e)
	},
	"onClick:prepend": lp(),
	"onClick:append": lp(),
	...Fm(),
	...zv(),
	...Bf(ev(), [
		"maxWidth",
		"minWidth",
		"width"
	]),
	...a_(),
	...Bb()
}, "VInput"), Ub = $()({
	name: "VInput",
	props: { ...Hb() },
	emits: { "update:modelValue": (e) => !0 },
	setup(e, { attrs: t, slots: n, emit: r }) {
		let { densityClasses: i } = Bv(e), { dimensionStyles: a } = tv(e), { themeClasses: o } = __(e), { rtlClasses: s } = Hh(), { InputIcon: c } = Nb(e), l = oi(), u = X(() => e.id || `input-${l}`), { errorMessages: d, isDirty: f, isDisabled: p, isReadonly: m, isPristine: h, isValid: g, isValidating: _, reset: v, resetValidation: y, validate: b, validationClasses: x } = Vb(e, "v-input", u), S = X(() => e.errorMessages?.length || !h.value && d.value.length ? d.value : e.hint && (e.persistentHint || e.focused) ? e.hint : e.messages), C = /* @__PURE__ */ L(() => S.value.length > 0), w = /* @__PURE__ */ L(() => !e.hideDetails || e.hideDetails === "auto" && (C.value || (e.detailsActive ?? !!n.details))), T = X(() => w.value ? `${u.value}-messages` : void 0), E = X(() => ({
			id: u,
			messagesId: T,
			isDirty: f,
			isDisabled: p,
			isReadonly: m,
			isPristine: h,
			isValid: g,
			isValidating: _,
			hasDetails: w,
			reset: v,
			resetValidation: y,
			validate: b
		})), D = /* @__PURE__ */ L(() => e.error || e.disabled ? void 0 : e.focused ? e.color : e.baseColor), ee = /* @__PURE__ */ L(() => {
			if (e.iconColor) return e.iconColor === !0 ? D.value : e.iconColor;
		});
		return uh(() => {
			let t = !!(n.prepend || e.prependIcon), r = !!(n.append || e.appendIcon);
			return G("div", {
				class: j([
					"v-input",
					`v-input--${e.direction}`,
					{
						"v-input--center-affix": e.centerAffix,
						"v-input--focused": e.focused,
						"v-input--glow": e.glow,
						"v-input--hide-spin-buttons": e.hideSpinButtons,
						"v-input--indent-details": e.indentDetails
					},
					i.value,
					o.value,
					s.value,
					x.value,
					e.class
				]),
				style: A([a.value, e.style])
			}, [
				t && G("div", {
					key: "prepend",
					class: "v-input__prepend"
				}, [n.prepend ? n.prepend(E.value) : e.prependIcon && K(c, {
					key: "prepend-icon",
					name: "prepend",
					color: ee.value
				}, null)]),
				n.default && G("div", { class: "v-input__control" }, [n.default?.(E.value)]),
				r && G("div", {
					key: "append",
					class: "v-input__append"
				}, [n.append ? n.append(E.value) : e.appendIcon && K(c, {
					key: "append-icon",
					name: "append",
					color: ee.value
				}, null)]),
				e.hideDetails !== !0 && G("div", {
					id: T.value,
					class: j(["v-input__details", { "v-input__details--hidden": !w.value }]),
					role: "alert",
					"aria-live": "polite"
				}, [K(Fb, {
					active: C.value,
					messages: S.value
				}, { message: n.message }), n.details?.(E.value)])
			]);
		}), {
			reset: v,
			resetValidation: y,
			validate: b,
			isValid: g,
			errorMessages: d
		};
	}
});
// node_modules/vuetify/lib/components/VSlideGroup/helpers.js
function Wb({ selectedElement: e, containerElement: t, isRtl: n, isHorizontal: r }) {
	let i = Jb(r, t), a = qb(r, n, t), o = Jb(r, e), s = Yb(r, e), c = o * .4;
	return a > s ? s - c : a + i < s + o ? s - i + o + c : a;
}
function Gb({ selectedElement: e, containerElement: t, isHorizontal: n }) {
	let r = Jb(n, t), i = Yb(n, e), a = Jb(n, e);
	return i - r / 2 + a / 2;
}
function Kb(e, t) {
	return t?.[e ? "scrollWidth" : "scrollHeight"] || 0;
}
function qb(e, t, n) {
	if (!n) return 0;
	let { scrollLeft: r, offsetWidth: i, scrollWidth: a } = n;
	return e ? t ? a - i + r : r : n.scrollTop;
}
function Jb(e, t) {
	return t?.[e ? "offsetWidth" : "offsetHeight"] || 0;
}
function Yb(e, t) {
	return t?.[e ? "offsetLeft" : "offsetTop"] || 0;
}
function Xb(e, t) {
	return /* @__PURE__ */ Bu(t) && t.endsWith("%") ? e * parseFloat(t) / 100 : parseFloat(String(t)) || e;
}
// node_modules/vuetify/lib/components/VSlideGroup/VSlideGroup.js
var Zb = Symbol.for("vuetify:v-slide-group"), Qb = Q({
	centerActive: Boolean,
	scrollDistance: {
		type: [String, Number],
		default: "100%",
		validator: (e) => /^-?\d*\.?\d+(px|%)?$/.test(String(e).trim())
	},
	scrollSnap: {
		type: String,
		validator: (e) => [
			"start",
			"center",
			"end"
		].includes(e)
	},
	scrollToActive: {
		type: Boolean,
		default: !0
	},
	contentClass: null,
	direction: {
		type: String,
		default: "horizontal"
	},
	gap: [Number, String],
	padding: [
		Number,
		String,
		Array
	],
	symbol: {
		type: null,
		default: Zb
	},
	nextIcon: {
		type: fh,
		default: "$next"
	},
	prevIcon: {
		type: fh,
		default: "$prev"
	},
	showArrows: {
		type: [Boolean, String],
		validator: (e) => /* @__PURE__ */ Hu(e) || [
			"always",
			"desktop",
			"mobile",
			"never"
		].includes(e)
	},
	...Fm(),
	...qg({ mobile: null }),
	...F_(),
	...Xv({ selectedClass: "v-slide-group-item--active" })
}, "VSlideGroup"), $b = $()({
	name: "VSlideGroup",
	props: Qb(),
	emits: {
		"update:modelValue": (e) => !0,
		edge: (e) => !0
	},
	setup(e, { emit: t, slots: n }) {
		let { isRtl: r } = Hh(), { displayClasses: i, mobile: a } = Jg(e), o = $v(e, e.symbol), s = /* @__PURE__ */ P(!1), c = /* @__PURE__ */ P(0), l = /* @__PURE__ */ P(0), u = /* @__PURE__ */ P(0), d = X(() => e.direction === "horizontal"), f = X(() => {
			let [t, n = t] = qf(e.padding).map((e) => Z(e));
			return {
				x: t,
				y: n,
				shorthand: t && `${n} ${t}`
			};
		}), p = Sp(), m = Sp(), h = lf(() => p.el), g = lf(() => m.el), _ = n_(), v = X(() => ({
			container: p.el,
			duration: 200,
			easing: "easeOutQuart"
		})), y = X(() => o.selected.value.length ? o.items.value.findIndex((e) => e.id === o.selected.value[0]) : -1), b = X(() => o.selected.value.length ? o.items.value.findIndex((e) => e.id === o.selected.value[o.selected.value.length - 1]) : -1);
		if (Cf) {
			let t = -1;
			z(() => [
				o.selected.value,
				h.width.value,
				h.height.value,
				g.width.value,
				g.height.value,
				d.value
			], () => {
				cancelAnimationFrame(t), t = requestAnimationFrame(() => {
					let t = d.value ? "width" : "height";
					if (l.value = h[t].value, u.value = g[t].value, s.value = l.value + 1 < u.value, e.scrollToActive && y.value >= 0 && m.el) {
						let t = m.el.children[b.value];
						S(t, e.centerActive);
					}
				});
			});
		}
		let x = /* @__PURE__ */ P(!1);
		function S(t, n) {
			if (e.scrollSnap) return w(pe(t, n));
			let i = 0;
			i = n ? Gb({
				containerElement: p.el,
				isHorizontal: d.value,
				selectedElement: t
			}) : Wb({
				containerElement: p.el,
				isHorizontal: d.value,
				isRtl: r.value,
				selectedElement: t
			}), w(k(i));
		}
		let C = 0;
		function w(t) {
			if (!Cf || !p.el) return;
			let n = Jb(d.value, p.el), r = Kb(d.value, p.el);
			if (r <= n || (t = Yf(t, 0, r - n), Math.abs(t - ie()) <= 1)) return;
			let i = d.value ? _.horizontal(t, v.value) : _(t, v.value);
			if (e.scrollSnap) {
				let e = p.el;
				e.style.scrollSnapType = "none", C++, i.finally(() => --C || (e.style.scrollSnapType = ""));
			}
		}
		function T(e) {
			if (x.value = !0, s.value && m.el && vp(e.target, ":focus-visible") !== !1) {
				for (let t of e.composedPath()) for (let e of m.el.children) if (e === t) {
					S(e);
					return;
				}
			}
		}
		function E(e) {
			x.value = !1;
		}
		let D = !1;
		function ee(e) {
			D || x.value || e.relatedTarget && m.el?.contains(e.relatedTarget) || re(), D = !1;
		}
		function te() {
			D = !0;
		}
		function ne(e) {
			if (!m.el) return;
			function t(t) {
				e.preventDefault(), re(t);
			}
			d.value ? e.key === "ArrowRight" ? t(r.value ? "prev" : "next") : e.key === "ArrowLeft" && t(r.value ? "next" : "prev") : e.key === "ArrowDown" ? t("next") : e.key === "ArrowUp" && t("prev"), e.key === "Home" ? t("first") : e.key === "End" && t("last");
		}
		function O(e, t) {
			if (!e) return;
			let n = e;
			do
				n = n?.[t === "next" ? "nextElementSibling" : "previousElementSibling"];
			while (n?.hasAttribute("disabled"));
			return n;
		}
		function re(e) {
			if (!m.el) return;
			let t;
			if (!e) t = fp(m.el)[0];
			else if (e === "next") {
				if (t = O(m.el.querySelector(":focus"), e), !t) return re("first");
			} else if (e === "prev") {
				if (t = O(m.el.querySelector(":focus"), e), !t) return re("last");
			} else e === "first" ? (t = m.el.firstElementChild, t?.hasAttribute("disabled") && (t = O(t, "next"))) : e === "last" && (t = m.el.lastElementChild, t?.hasAttribute("disabled") && (t = O(t, "prev")));
			t && t.focus({ preventScroll: !0 });
		}
		function k(e) {
			return d.value && r.value ? Kb(!0, p.el) - Jb(!0, p.el) - e : e;
		}
		function ie() {
			return k(qb(d.value, r.value, p.el));
		}
		function ae(e) {
			let t = Jb(d.value, e), n = d.value && r.value ? Kb(!0, p.el) - e.offsetLeft - t : Yb(d.value, e);
			return {
				start: n,
				end: n + t
			};
		}
		function oe() {
			return m.el ? Array.from(m.el.children, ae) : [];
		}
		function se() {
			if (!f.value.x) return 0;
			let e = getComputedStyle(m.el);
			return parseFloat(d.value ? e.paddingLeft : e.paddingTop);
		}
		function ce(t, n = se()) {
			return e.scrollSnap === "end" ? t.end + n - l.value : e.scrollSnap === "center" ? (t.start + t.end - l.value) / 2 : t.start - n;
		}
		function le() {
			let e = se();
			return oe().map((t) => ce(t, e));
		}
		function ue(e) {
			return oe().find((t) => t.start < e - 1 && t.end > e + 1);
		}
		function de(e) {
			return (t) => !e || t <= e.start + 1 && t + l.value >= e.end - 1;
		}
		function fe(e) {
			return (t, n) => Math.abs(n - e) < Math.abs(t - e) ? n : t;
		}
		function pe(e, t) {
			let n = ae(e), r = t ? (n.start + n.end - l.value) / 2 : ie();
			return le().filter(de(n)).reduce(fe(r), ce(n));
		}
		function me(e, t) {
			let n = t > 0, r = e + t, i = le().filter((t) => n ? t > e + 1 : t < e - 1), a = i.filter(de(ue(n ? r : e))), o = a.length ? a : i;
			return (n ? o.findLast((e) => e <= r) ?? o[0] : o.find((e) => e >= r) ?? o.at(-1)) ?? r;
		}
		function he(t) {
			if (!p.el || !l.value) return;
			if (/* @__PURE__ */ Uu(t) && "index" in t) {
				let n = m.el?.children[t.index];
				n && S(n, e.centerActive);
				return;
			}
			let n = ie(), r = /* @__PURE__ */ Bu(t) ? e.scrollDistance : t.by, i = Xb(l.value, r) * (t === "prev" ? -1 : 1);
			w(e.scrollSnap ? me(n, i) : n + i);
		}
		let ge = X(() => ({
			next: o.next,
			prev: o.prev,
			select: o.select,
			isSelected: o.isSelected
		})), _e = X(() => s.value || Math.abs(c.value) > 0), ve = X(() => {
			switch (e.showArrows) {
				case "never": return !1;
				case "always": return !0;
				case "desktop": return !a.value;
				case !0: return _e.value;
				case "mobile": return a.value || _e.value;
				default: return !a.value && _e.value;
			}
		}), ye = X(() => Math.abs(c.value) > 1), be = X(() => _e.value ? u.value - l.value - Math.abs(c.value) > 1 : !1);
		function xe() {
			let e = ye.value, n = be.value;
			c.value = ie(), e && !ye.value && t("edge", "start"), n && !be.value && t("edge", "end");
		}
		return uh(() => K(e.tag, {
			class: j([
				"v-slide-group",
				{
					"v-slide-group--vertical": !d.value,
					"v-slide-group--has-affixes": ve.value,
					"v-slide-group--is-overflowing": s.value,
					"v-slide-group--snap": !!e.scrollSnap
				},
				i.value,
				e.class
			]),
			style: A([{
				"--v-slide-group-padding-x": f.value.x,
				"--v-slide-group-padding-y": f.value.y
			}, e.style]),
			tabindex: x.value || o.selected.value.length ? -1 : 0,
			onFocus: ee
		}, { default: () => [
			ve.value && G("div", {
				key: "prev",
				class: j(["v-slide-group__prev", { "v-slide-group__prev--disabled": !ye.value }]),
				onMousedown: te,
				onClick: () => ye.value && he("prev")
			}, [n.prev?.(ge.value) ?? K(q_, null, { default: () => [K(sy, { icon: r.value ? e.nextIcon : e.prevIcon }, null)] })]),
			G("div", {
				key: "container",
				ref: p,
				class: j(["v-slide-group__container", e.contentClass]),
				style: {
					"--v-slide-group-snap-align": e.scrollSnap,
					scrollPadding: f.value.shorthand
				},
				onScroll: xe
			}, [G("div", {
				ref: m,
				class: "v-slide-group__content",
				style: {
					gap: Z(e.gap),
					padding: f.value.shorthand
				},
				onFocusin: T,
				onFocusout: E,
				onKeydown: ne
			}, [n.default?.(ge.value)])]),
			ve.value && G("div", {
				key: "next",
				class: j(["v-slide-group__next", { "v-slide-group__next--disabled": !be.value }]),
				onMousedown: te,
				onClick: () => be.value && he("next")
			}, [n.next?.(ge.value) ?? K(q_, null, { default: () => [K(sy, { icon: r.value ? e.prevIcon : e.nextIcon }, null)] })])
		] })), {
			selected: o.selected,
			slide: he,
			scrollOffset: c,
			focus: re,
			hasPrev: ye,
			hasNext: be,
			hasOverflow: s
		};
	}
}), ex = Symbol.for("vuetify:v-chip-group"), tx = Q({
	baseColor: String,
	column: Boolean,
	filter: Boolean,
	valueComparator: {
		type: Function,
		default: Qm
	},
	...Qb({ scrollToActive: !1 }),
	...Fm(),
	...Xv({ selectedClass: "v-chip--selected" }),
	...F_(),
	...a_(),
	...Kv({ variant: "tonal" })
}, "VChipGroup");
$()({
	name: "VChipGroup",
	props: tx(),
	emits: { "update:modelValue": (e) => !0 },
	setup(e, { slots: t }) {
		let { themeClasses: n } = __(e), { isSelected: r, select: i, next: a, prev: o, selected: s } = $v(e, ex);
		return Um({ VChip: {
			baseColor: /* @__PURE__ */ L(() => e.baseColor),
			color: /* @__PURE__ */ L(() => e.color),
			disabled: /* @__PURE__ */ L(() => e.disabled),
			filter: /* @__PURE__ */ L(() => e.filter),
			variant: /* @__PURE__ */ L(() => e.variant)
		} }), uh(() => K($b, Y($b.filterProps(e), {
			class: [
				"v-chip-group",
				{ "v-chip-group--column": e.column },
				n.value,
				e.class
			],
			style: e.style
		}), { default: () => [t.default?.({
			isSelected: r,
			select: i,
			next: a,
			prev: o,
			selected: s.value
		})] })), {};
	}
});
// node_modules/vuetify/lib/components/VChip/VChip.js
var nx = Q({
	activeClass: String,
	appendAvatar: String,
	appendIcon: fh,
	baseColor: String,
	closable: Boolean,
	closeIcon: {
		type: fh,
		default: "$delete"
	},
	closeLabel: {
		type: String,
		default: "$vuetify.close"
	},
	draggable: Boolean,
	filter: Boolean,
	filterIcon: {
		type: fh,
		default: "$complete"
	},
	label: Boolean,
	link: {
		type: Boolean,
		default: void 0
	},
	pill: Boolean,
	prependAvatar: String,
	prependIcon: fh,
	ripple: {
		type: [Boolean, Object],
		default: !0
	},
	text: {
		type: [
			String,
			Number,
			Boolean
		],
		default: void 0
	},
	modelValue: {
		type: Boolean,
		default: !0
	},
	onClick: lp(),
	onClickOnce: lp(),
	...Cv(),
	...Fm(),
	...zv(),
	...Tv(),
	...Zv(),
	...mv(),
	...Ny(),
	...Hv(),
	...F_({ tag: "span" }),
	...a_(),
	...Kv({ variant: "tonal" })
}, "VChip"), rx = $()({
	name: "VChip",
	directives: { vRipple: ib },
	props: nx(),
	emits: {
		"click:close": (e) => !0,
		"update:modelValue": (e) => !0,
		"group:selected": (e) => !0,
		click: (e) => !0
	},
	setup(e, { attrs: t, emit: n, slots: r }) {
		let { t: i } = zh(), { borderClasses: a } = wv(e), { densityClasses: o } = Bv(e), { elevationClasses: s } = Ev(e), { roundedClasses: c, roundedStyles: l } = hv(e), { sizeClasses: u } = Uv(e), { themeClasses: d } = __(e), f = wh(e, "modelValue"), p = Qv(e, ex, !1), m = Qv(e, Zb, !1), h = My(e, t), g = /* @__PURE__ */ L(() => e.link !== !1 && h.isLink.value), _ = X(() => !e.disabled && e.link !== !1 && (!!p || e.link || h.isClickable.value)), v = /* @__PURE__ */ L(() => ({
			"aria-label": i(e.closeLabel),
			disabled: e.disabled,
			onClick(e) {
				e.preventDefault(), e.stopPropagation(), f.value = !1, n("click:close", e);
			}
		}));
		z(f, (e) => {
			e ? (p?.register(), m?.register()) : (p?.unregister(), m?.unregister());
		});
		let { colorClasses: y, colorStyles: b, variantClasses: x } = qv(() => ({
			color: !p || p.isSelected.value ? e.color ?? e.baseColor : e.baseColor,
			variant: e.variant
		}));
		function S(e) {
			n("click", e), _.value && (h.navigate.value?.(e), p?.toggle());
		}
		function C(e) {
			(e.key === "Enter" || e.key === " ") && (e.preventDefault(), S(e));
		}
		return () => {
			let t = h.isLink.value ? "a" : e.tag, n = !!(e.appendIcon || e.appendAvatar), i = !!(n || r.append), m = !!(r.close || e.closable), w = !!(r.filter || e.filter) && p, T = !!(e.prependIcon || e.prependAvatar), E = !!(T || r.prepend);
			return f.value && _r(K(t, Y(h.linkProps, {
				class: [
					"v-chip",
					{
						"v-chip--disabled": e.disabled,
						"v-chip--label": e.label,
						"v-chip--link": _.value,
						"v-chip--filter": w,
						"v-chip--pill": e.pill,
						[`${e.activeClass}`]: e.activeClass && h.isActive?.value
					},
					d.value,
					a.value,
					y.value,
					o.value,
					s.value,
					c.value,
					u.value,
					x.value,
					p?.selectedClass.value,
					e.class
				],
				style: [
					b.value,
					l.value,
					e.style
				],
				disabled: e.disabled || void 0,
				draggable: e.draggable,
				tabindex: _.value ? 0 : void 0,
				onClick: (_.value || e.onClick || e.onClickOnce) && S,
				onKeydown: _.value && !g.value && C
			}), { default: () => [
				Gv(_.value, "v-chip"),
				w && K(Z_, { key: "filter" }, { default: () => [_r(G("div", { class: "v-chip__filter" }, [r.filter ? K($_, {
					key: "filter-defaults",
					disabled: !e.filterIcon,
					defaults: { VIcon: { icon: e.filterIcon } }
				}, r.filter) : K(sy, {
					key: "filter-icon",
					icon: e.filterIcon
				}, null)]), [[Hc, p.isSelected.value]])] }),
				E && G("div", {
					key: "prepend",
					class: "v-chip__prepend"
				}, [r.prepend ? K($_, {
					key: "prepend-defaults",
					disabled: !T,
					defaults: {
						VAvatar: {
							image: e.prependAvatar,
							start: !0
						},
						VIcon: {
							icon: e.prependIcon,
							start: !0
						}
					}
				}, r.prepend) : G(V, null, [e.prependIcon && K(sy, {
					key: "prepend-icon",
					icon: e.prependIcon,
					start: !0
				}, null), e.prependAvatar && K(yb, {
					key: "prepend-avatar",
					image: e.prependAvatar,
					start: !0
				}, null)])]),
				G("div", {
					class: "v-chip__content",
					"data-no-activator": ""
				}, [r.default?.({
					isSelected: p?.isSelected.value,
					selectedClass: p?.selectedClass.value,
					select: p?.select,
					toggle: p?.toggle,
					value: p?.value.value,
					disabled: e.disabled
				}) ?? M(e.text)]),
				i && G("div", {
					key: "append",
					class: "v-chip__append"
				}, [r.append ? K($_, {
					key: "append-defaults",
					disabled: !n,
					defaults: {
						VAvatar: {
							end: !0,
							image: e.appendAvatar
						},
						VIcon: {
							end: !0,
							icon: e.appendIcon
						}
					}
				}, r.append) : G(V, null, [e.appendIcon && K(sy, {
					key: "append-icon",
					end: !0,
					icon: e.appendIcon
				}, null), e.appendAvatar && K(yb, {
					key: "append-avatar",
					end: !0,
					image: e.appendAvatar
				}, null)])]),
				m && G("button", Y({
					key: "close",
					class: "v-chip__close",
					type: "button",
					"data-testid": "close-chip"
				}, v.value), [r.close ? K($_, {
					key: "close-defaults",
					defaults: { VIcon: {
						icon: e.closeIcon,
						size: "x-small"
					} }
				}, r.close) : K(sy, {
					key: "close-icon",
					icon: e.closeIcon,
					size: "x-small"
				}, null)])
			] }), [[
				ib,
				_.value && e.ripple,
				null
			]]);
		};
	}
}), ix = [
	"dotted",
	"dashed",
	"solid",
	"double"
], ax = Q({
	color: String,
	contentOffset: [
		Number,
		String,
		Array
	],
	gradient: Boolean,
	inset: Boolean,
	length: [Number, String],
	opacity: [Number, String],
	thickness: [Number, String],
	vertical: Boolean,
	variant: {
		type: String,
		default: "solid",
		validator: (e) => ix.includes(e)
	},
	...Fm(),
	...a_()
}, "VDivider"), ox = $()({
	name: "VDivider",
	props: ax(),
	setup(e, { attrs: t, slots: n }) {
		let { themeClasses: r } = __(e), { textColorClasses: i, textColorStyles: a } = ov(() => e.color), o = X(() => {
			let t = {};
			return e.length && (t[e.vertical ? "height" : "width"] = Z(e.length)), e.thickness && (t[e.vertical ? "borderRightWidth" : "borderTopWidth"] = Z(e.thickness)), t;
		}), s = /* @__PURE__ */ L(() => {
			let t = Array.isArray(e.contentOffset) ? e.contentOffset[0] : e.contentOffset, n = Array.isArray(e.contentOffset) ? e.contentOffset[1] : 0;
			return {
				marginBlock: e.vertical && t ? Z(t) : void 0,
				marginInline: !e.vertical && t ? Z(t) : void 0,
				transform: n ? `translate${e.vertical ? "X" : "Y"}(${Z(n)})` : void 0
			};
		});
		return uh(() => {
			let c = t.role, l = !!n.default, u = G("hr", {
				class: j([
					{
						"v-divider": !0,
						"v-divider--gradient": e.gradient && !n.default,
						"v-divider--inset": e.inset,
						"v-divider--vertical": e.vertical
					},
					r.value,
					i.value,
					e.class
				]),
				style: A([
					o.value,
					a.value,
					{ "--v-border-opacity": e.opacity },
					{ "border-style": e.variant },
					e.style
				]),
				"aria-orientation": !l && !c ? e.vertical ? "vertical" : "horizontal" : void 0,
				role: l ? void 0 : c
			}, null);
			return l ? G("div", { class: j(["v-divider__wrapper", {
				"v-divider__wrapper--gradient": e.gradient,
				"v-divider__wrapper--inset": e.inset,
				"v-divider__wrapper--vertical": e.vertical
			}]) }, [
				u,
				G("div", {
					class: "v-divider__content",
					style: A(s.value)
				}, [n.default()]),
				u
			]) : u;
		}), {};
	}
}), sx = qm({
	name: "VHighlight",
	props: Q({
		text: {
			type: String,
			default: ""
		},
		query: [String, Array],
		matches: Array,
		matchAll: Boolean,
		ignoreCase: Boolean,
		ignoreAccents: [Boolean, String],
		color: String,
		opacity: [String, Number],
		markClass: String,
		...F_({ tag: "span" })
	}, "VHighlight")(),
	setup(e) {
		let t = X(() => /* @__PURE__ */ gf(() => e.text, () => e.query, {
			matches: () => e.matches,
			matchAll: () => e.matchAll,
			ignoreCase: () => e.ignoreCase,
			ignoreAccents: () => e.ignoreAccents ?? !1
		})), { textColorClasses: n, textColorStyles: r } = ov(() => e.color);
		return () => K(e.tag, { class: "v-highlight" }, { default: () => [t.value.map((t, i) => t.match ? G("mark", {
			key: i,
			class: j([
				"v-highlight__mark",
				n.value,
				e.markClass
			]),
			style: A([r.value, { "--v-highlight-opacity": e.opacity }])
		}, [t.text]) : G("span", { key: i }, [t.text]))] });
	}
}), cx = Symbol.for("vuetify:list");
function lx(e = { filterable: !1 }) {
	let t = br(cx, {
		filterable: !1,
		hasPrepend: /* @__PURE__ */ P(!1),
		updateHasPrepend: () => null,
		trackingIndex: /* @__PURE__ */ P(-1),
		navigationStrategy: /* @__PURE__ */ P("focus"),
		uid: ""
	}), { filterable: n, trackingIndex: r = t.trackingIndex, navigationStrategy: i = t.navigationStrategy, uid: a = t.uid || oi() } = e, o = {
		filterable: t.filterable || n,
		hasPrepend: /* @__PURE__ */ P(!1),
		updateHasPrepend: (e) => {
			e && (o.hasPrepend.value = e);
		},
		trackingIndex: r,
		navigationStrategy: i,
		uid: a
	};
	return yr(cx, o), t;
}
function ux() {
	return br(cx, null);
}
// node_modules/vuetify/lib/composables/nested/activeStrategies.js
var dx = (e) => {
	let t = {
		activate: ({ id: t, value: n, activated: r }) => (t = /* @__PURE__ */ sn(t), e && !n && r.size === 1 && r.has(t) || (n ? r.add(t) : r.delete(t)), r),
		in: (e, n, r) => {
			let i = /* @__PURE__ */ new Set();
			if (!/* @__PURE__ */ qu(e)) for (let a of qf(e)) i = t.activate({
				id: a,
				value: !0,
				activated: new Set(i),
				children: n,
				parents: r
			});
			return i;
		},
		out: (e) => Array.from(e)
	};
	return t;
}, fx = (e) => {
	let t = dx(e);
	return {
		activate: ({ activated: e, id: n, ...r }) => {
			n = /* @__PURE__ */ sn(n);
			let i = e.has(n) ? /* @__PURE__ */ new Set([n]) : /* @__PURE__ */ new Set();
			return t.activate({
				...r,
				id: n,
				activated: i
			});
		},
		in: (e, n, r) => {
			let i = /* @__PURE__ */ new Set();
			if (!/* @__PURE__ */ qu(e)) {
				let a = qf(e);
				a.length && (i = t.in(a.slice(0, 1), n, r));
			}
			return i;
		},
		out: (e, n, r) => t.out(e, n, r)
	};
}, px = (e) => {
	let t = dx(e);
	return {
		activate: ({ id: e, activated: n, children: r, ...i }) => (e = /* @__PURE__ */ sn(e), r.has(e) ? n : t.activate({
			id: e,
			activated: n,
			children: r,
			...i
		})),
		in: t.in,
		out: t.out
	};
}, mx = (e) => {
	let t = fx(e);
	return {
		activate: ({ id: e, activated: n, children: r, ...i }) => (e = /* @__PURE__ */ sn(e), r.has(e) ? n : t.activate({
			id: e,
			activated: n,
			children: r,
			...i
		})),
		in: t.in,
		out: t.out
	};
}, hx = {
	open: ({ id: e, value: t, opened: n, parents: r }) => {
		if (t) {
			let t = /* @__PURE__ */ new Set();
			t.add(e);
			let n = r.get(e);
			for (; !/* @__PURE__ */ qu(n);) t.add(n), n = r.get(n);
			return t;
		}
		return n.delete(e), n;
	},
	select: () => null
}, gx = {
	open: ({ id: e, value: t, opened: n, parents: r }) => {
		if (t) {
			let t = r.get(e);
			for (n.add(e); !/* @__PURE__ */ qu(t) && t !== e;) n.add(t), t = r.get(t);
			return n;
		}
		return n.delete(e), n;
	},
	select: () => null
}, _x = {
	open: gx.open,
	select: ({ id: e, value: t, opened: n, parents: r }) => {
		if (!t) return n;
		let i = [], a = r.get(e);
		for (; !/* @__PURE__ */ qu(a);) i.push(a), a = r.get(a);
		return new Set(i);
	}
}, vx = (e) => {
	let t = {
		select: ({ id: t, value: n, selected: r }) => {
			if (t = /* @__PURE__ */ sn(t), e && !n) {
				let e = Array.from(r.entries()).reduce((e, [t, n]) => (n === "on" && e.push(t), e), []);
				if (e.length === 1 && e[0] === t) return r;
			}
			return r.set(t, n ? "on" : "off"), r;
		},
		in: (e, n, r, i) => {
			let a = /* @__PURE__ */ new Map();
			for (let o of e || []) t.select({
				id: o,
				value: !0,
				selected: a,
				children: n,
				parents: r,
				disabled: i
			});
			return a;
		},
		out: (e) => {
			let t = [];
			for (let [n, r] of e.entries()) r === "on" && t.push(n);
			return t;
		}
	};
	return t;
}, yx = (e) => {
	let t = vx(e);
	return {
		select: ({ selected: e, id: n, ...r }) => {
			n = /* @__PURE__ */ sn(n);
			let i = e.has(n) ? /* @__PURE__ */ new Map([[n, e.get(n)]]) : /* @__PURE__ */ new Map();
			return t.select({
				...r,
				id: n,
				selected: i
			});
		},
		in: (e, n, r, i) => e?.length ? t.in(e.slice(0, 1), n, r, i) : /* @__PURE__ */ new Map(),
		out: (e, n, r) => t.out(e, n, r)
	};
}, bx = (e) => {
	let t = vx(e);
	return {
		select: ({ id: e, selected: n, children: r, ...i }) => (e = /* @__PURE__ */ sn(e), r.has(e) ? n : t.select({
			id: e,
			selected: n,
			children: r,
			...i
		})),
		in: t.in,
		out: t.out
	};
}, xx = (e) => {
	let t = yx(e);
	return {
		select: ({ id: e, selected: n, children: r, ...i }) => (e = /* @__PURE__ */ sn(e), r.has(e) ? n : t.select({
			id: e,
			selected: n,
			children: r,
			...i
		})),
		in: t.in,
		out: t.out
	};
}, Sx = (e) => {
	let t = {
		select: ({ id: t, value: n, selected: r, children: i, parents: a, disabled: o }) => {
			t = /* @__PURE__ */ sn(t);
			let s = new Map(r), c = [t];
			for (; c.length;) {
				let e = c.shift();
				o.has(e) || r.set(/* @__PURE__ */ sn(e), n ? "on" : "off"), i.has(e) && c.push(...i.get(e));
			}
			let l = /* @__PURE__ */ sn(a.get(t));
			for (; l;) {
				let e = !0, t = !0;
				for (let n of i.get(l)) {
					let i = /* @__PURE__ */ sn(n);
					if (!o.has(i) && (r.get(i) !== "on" && (e = !1), r.has(i) && r.get(i) !== "off" && (t = !1), !e && !t)) break;
				}
				r.set(l, e ? "on" : t ? "off" : "indeterminate"), l = /* @__PURE__ */ sn(a.get(l));
			}
			return e && !n && Array.from(r.entries()).reduce((e, [t, n]) => (n === "on" && e.push(t), e), []).length === 0 ? s : r;
		},
		in: (e, n, r) => {
			let i = /* @__PURE__ */ new Map();
			for (let a of e || []) i = t.select({
				id: a,
				value: !0,
				selected: i,
				children: n,
				parents: r,
				disabled: /* @__PURE__ */ new Set()
			});
			return i;
		},
		out: (e, t) => {
			let n = [];
			for (let [r, i] of e.entries()) i === "on" && !t.has(r) && n.push(r);
			return n;
		}
	};
	return t;
}, Cx = (e) => {
	let t = Sx(e);
	return {
		select: t.select,
		in: t.in,
		out: (e, t, n) => {
			let r = [];
			for (let [t, i] of e.entries()) if (i === "on") {
				if (n.has(t)) {
					let r = n.get(t);
					if (e.get(r) === "on") continue;
				}
				r.push(t);
			}
			return r;
		}
	};
}, wx = (e) => {
	let t = {
		select: Sx(e).select,
		in: (e, n, r, i) => {
			let a = /* @__PURE__ */ new Map();
			for (let o of e || []) n.has(o) || (a = t.select({
				id: o,
				value: !0,
				selected: a,
				children: n,
				parents: r,
				disabled: i
			}));
			return a;
		},
		out: (e) => {
			let t = [];
			for (let [n, r] of e.entries()) (r === "on" || r === "indeterminate") && t.push(n);
			return t;
		}
	};
	return t;
}, Tx = Symbol.for("vuetify:nested"), Ex = {
	id: /* @__PURE__ */ P(),
	root: {
		itemsRegistration: /* @__PURE__ */ N("render"),
		register: () => null,
		unregister: () => null,
		updateDisabled: () => null,
		children: /* @__PURE__ */ N(/* @__PURE__ */ new Map()),
		parents: /* @__PURE__ */ N(/* @__PURE__ */ new Map()),
		disabled: /* @__PURE__ */ N(/* @__PURE__ */ new Set()),
		open: () => null,
		openOnSelect: () => null,
		activate: () => null,
		select: () => null,
		activatable: /* @__PURE__ */ N(!1),
		scrollToActive: /* @__PURE__ */ N(!1),
		selectable: /* @__PURE__ */ N(!1),
		opened: /* @__PURE__ */ N(/* @__PURE__ */ new Set()),
		activated: /* @__PURE__ */ N(/* @__PURE__ */ new Set()),
		selected: /* @__PURE__ */ N(/* @__PURE__ */ new Map()),
		selectedValues: /* @__PURE__ */ N([]),
		getPath: () => []
	}
}, Dx = Q({
	activatable: Boolean,
	selectable: Boolean,
	activeStrategy: [
		String,
		Function,
		Object
	],
	selectStrategy: [
		String,
		Function,
		Object
	],
	openStrategy: [String, Object],
	opened: null,
	activated: null,
	selected: null,
	mandatory: Boolean,
	itemsRegistration: {
		type: String,
		default: "render"
	}
}, "nested"), Ox = (e, { items: t, returnObject: n, scrollToActive: r, valueComparator: i }) => {
	let a = !1, o = /* @__PURE__ */ P(/* @__PURE__ */ new Map()), s = /* @__PURE__ */ P(/* @__PURE__ */ new Map()), c = /* @__PURE__ */ P(/* @__PURE__ */ new Set()), l = wh(e, "opened", e.opened, (e) => new Set(Array.isArray(e) ? e.map((e) => /* @__PURE__ */ sn(e)) : e), (e) => [...e.values()]), u = null;
	function d() {
		return u || queueMicrotask(() => {
			u = null;
		}), u ?? l.value;
	}
	function f(e) {
		u = e, l.value = e;
	}
	let p = X(() => {
		if (/* @__PURE__ */ zu(e.activeStrategy)) return e.activeStrategy(e.mandatory);
		if (/* @__PURE__ */ Uu(e.activeStrategy)) return e.activeStrategy;
		switch (e.activeStrategy) {
			case "leaf": return px(e.mandatory);
			case "single-leaf": return mx(e.mandatory);
			case "independent": return dx(e.mandatory);
			default: return fx(e.mandatory);
		}
	}), m = X(() => {
		if (/* @__PURE__ */ zu(e.selectStrategy)) return e.selectStrategy(e.mandatory);
		if (/* @__PURE__ */ Uu(e.selectStrategy)) return e.selectStrategy;
		switch (e.selectStrategy) {
			case "single-leaf": return xx(e.mandatory);
			case "leaf": return bx(e.mandatory);
			case "independent": return vx(e.mandatory);
			case "single-independent": return yx(e.mandatory);
			case "trunk": return Cx(e.mandatory);
			case "branch": return wx(e.mandatory);
			default: return Sx(e.mandatory);
		}
	}), h = X(() => {
		if (/* @__PURE__ */ Uu(e.openStrategy)) return e.openStrategy;
		switch (e.openStrategy) {
			case "list": return _x;
			case "single": return hx;
			default: return gx;
		}
	}), g = X(() => {
		let e = [], n = [...t.value];
		for (; n.length;) {
			let t = n.pop();
			e.push(t), t.children && n.push(...t.children);
		}
		return e;
	});
	function _(e) {
		let t = I(i);
		if (!t) return e;
		let r = I(n);
		for (let n of g.value) {
			let i = r ? /* @__PURE__ */ sn(n.raw) : n.value;
			if (t(e, i)) return i;
		}
		return e;
	}
	let v = wh(e, "activated", e.activated, (e) => p.value.in(Array.isArray(e) ? e.map(_) : e, o.value, s.value), (e) => p.value.out(e, o.value, s.value)), y = wh(e, "selected", e.selected, (e) => m.value.in(Array.isArray(e) ? e.map(_) : e, o.value, s.value, c.value), (e) => m.value.out(e, o.value, s.value));
	ta(() => {
		a = !0;
	});
	function b(e) {
		let t = [], n = /* @__PURE__ */ sn(e);
		for (; !/* @__PURE__ */ Ju(n);) t.unshift(n), n = s.value.get(n);
		return t;
	}
	let x = Im("nested"), S = /* @__PURE__ */ new Set(), C = dh(() => {
		Zn(() => {
			o.value = new Map(o.value), s.value = new Map(s.value);
		});
	}, 100);
	z(() => [t.value, I(n)], () => {
		e.itemsRegistration === "props" && w();
	}, { immediate: !0 });
	function w() {
		let e = /* @__PURE__ */ new Map(), r = /* @__PURE__ */ new Map(), i = /* @__PURE__ */ new Set(), a = I(n) ? (e) => /* @__PURE__ */ sn(e.raw) : (e) => e.value, l = [...t.value], u = 0;
		for (; u < l.length;) {
			let t = l[u++], n = a(t);
			if (t.children) {
				let i = [];
				for (let r of t.children) {
					let t = a(r);
					e.set(t, n), i.push(t), l.push(r);
				}
				r.set(n, i);
			}
			t.props.disabled && i.add(n);
		}
		o.value = r, s.value = e, c.value = i;
	}
	let T = {
		id: /* @__PURE__ */ P(),
		root: {
			opened: l,
			activatable: /* @__PURE__ */ L(() => e.activatable),
			scrollToActive: /* @__PURE__ */ L(() => I(r)),
			selectable: /* @__PURE__ */ L(() => e.selectable),
			activated: v,
			selected: y,
			selectedValues: X(() => {
				let e = [];
				for (let [t, n] of y.value.entries()) n === "on" && e.push(t);
				return e;
			}),
			itemsRegistration: /* @__PURE__ */ L(() => e.itemsRegistration),
			register: (e, t, n, r) => {
				S.has(e) ? Au(`Multiple nodes with the same ID\n\t${b(e).map(String).join(" -> ")}\n\t${b(t).concat(e).map(String).join(" -> ")}`) : (S.add(e), t && e !== t && s.value.set(e, t), n && c.value.add(e), r && o.value.set(e, []), /* @__PURE__ */ qu(t) || o.value.set(t, [...o.value.get(t) || [], e]), C());
			},
			unregister: (e) => {
				if (a) return;
				S.delete(e), o.value.delete(e), c.value.delete(e);
				let t = s.value.get(e);
				if (t) {
					let n = o.value.get(t) ?? [];
					o.value.set(t, n.filter((t) => t !== e));
				}
				s.value.delete(e), C();
			},
			updateDisabled: (e, t) => {
				t ? c.value.add(e) : c.value.delete(e);
			},
			open: (e, t, n) => {
				x.emit("click:open", {
					id: e,
					value: t,
					path: b(e),
					event: n
				});
				let r = h.value.open({
					id: e,
					value: t,
					opened: new Set(d()),
					children: o.value,
					parents: s.value,
					event: n
				});
				r && f(r);
			},
			openOnSelect: (e, t, n) => {
				let r = h.value.select({
					id: e,
					value: t,
					selected: new Map(y.value),
					opened: new Set(d()),
					children: o.value,
					parents: s.value,
					event: n
				});
				r && f(r);
			},
			select: (e, t, n) => {
				x.emit("click:select", {
					id: e,
					value: t,
					path: b(e),
					event: n
				});
				let r = m.value.select({
					id: e,
					value: t,
					selected: new Map(y.value),
					children: o.value,
					parents: s.value,
					disabled: c.value,
					event: n
				});
				r && (y.value = r), T.root.openOnSelect(e, t, n);
			},
			activate: (t, n, r) => {
				if (!e.activatable) return T.root.select(t, !0, r);
				x.emit("click:activate", {
					id: t,
					value: n,
					path: b(t),
					event: r
				});
				let i = p.value.activate({
					id: t,
					value: n,
					activated: new Set(v.value),
					children: o.value,
					parents: s.value,
					event: r
				});
				if (i.size !== v.value.size) v.value = i;
				else {
					for (let e of i) if (!v.value.has(e)) {
						v.value = i;
						return;
					}
					for (let e of v.value) if (!i.has(e)) {
						v.value = i;
						return;
					}
				}
			},
			children: o,
			parents: s,
			disabled: c,
			getPath: b
		}
	};
	return yr(Tx, T), T.root;
}, kx = (e, t, n) => {
	let r = br(Tx, Ex), i = Symbol("nested item"), a = X(() => {
		let t = /* @__PURE__ */ sn(I(e));
		return /* @__PURE__ */ Ju(t) ? i : t;
	}), o = {
		...r,
		id: a,
		open: (e, t) => r.root.open(a.value, e, t),
		openOnSelect: (e, t) => r.root.openOnSelect(a.value, e, t),
		isOpen: X(() => r.root.opened.value.has(a.value)),
		parent: X(() => r.root.parents.value.get(a.value)),
		activate: (e, t) => r.root.activate(a.value, e, t),
		isActivated: X(() => r.root.activated.value.has(a.value)),
		scrollToActive: r.root.scrollToActive,
		select: (e, t) => r.root.select(a.value, e, t),
		isSelected: X(() => r.root.selected.value.get(a.value) === "on"),
		isIndeterminate: X(() => r.root.selected.value.get(a.value) === "indeterminate"),
		isLeaf: X(() => !r.root.children.value.get(a.value)),
		isGroupActivator: r.isGroupActivator
	};
	return Zi(() => {
		r.isGroupActivator || r.root.itemsRegistration.value === "props" || Zn(() => {
			r.root.register(a.value, r.id.value, I(t), n);
		});
	}), ta(() => {
		r.isGroupActivator || r.root.itemsRegistration.value === "props" || r.root.unregister(a.value);
	}), z(a, (e, i) => {
		r.isGroupActivator || r.root.itemsRegistration.value === "props" || (r.root.unregister(i), Zn(() => {
			r.root.register(e, r.id.value, I(t), n);
		}));
	}), z(() => I(t), (e) => {
		r.root.updateDisabled(a.value, e);
	}), n && yr(Tx, o), o;
}, Ax = () => {
	yr(Tx, {
		...br(Tx, Ex),
		isGroupActivator: !0
	});
}, jx = qm({
	name: "VListGroupActivator",
	setup(e, { slots: t }) {
		return Ax(), () => t.default?.();
	}
}), Mx = Q({
	activeColor: String,
	baseColor: String,
	color: String,
	collapseIcon: {
		type: fh,
		default: "$collapse"
	},
	disabled: Boolean,
	expandIcon: {
		type: fh,
		default: "$expand"
	},
	rawId: [String, Number],
	prependIcon: fh,
	appendIcon: fh,
	fluid: Boolean,
	subgroup: Boolean,
	title: String,
	value: null,
	...Fm(),
	...F_()
}, "VListGroup"), Nx = $()({
	name: "VListGroup",
	props: Mx(),
	setup(e, { slots: t }) {
		let { isOpen: n, open: r, id: i } = kx(() => e.value, () => e.disabled, !0), a = X(() => `v-list-group--id-${String(e.rawId ?? i.value)}`), o = ux(), { isBooted: s } = Fv(), c = br(Tx), l = /* @__PURE__ */ L(() => c?.root?.itemsRegistration.value === "render");
		function u(e) {
			["INPUT", "TEXTAREA"].includes(e.target?.tagName) || r(!n.value, e);
		}
		let d = X(() => ({
			onClick: u,
			class: "v-list-group__header",
			id: a.value
		})), f = X(() => n.value ? e.collapseIcon : e.expandIcon), p = X(() => ({ VListItem: {
			activeColor: e.activeColor,
			baseColor: e.baseColor,
			color: e.color,
			prependIcon: e.prependIcon || e.subgroup && f.value,
			appendIcon: e.appendIcon || !e.subgroup && f.value,
			title: e.title,
			value: e.value
		} }));
		return uh(() => K(e.tag, {
			class: j([
				"v-list-group",
				{
					"v-list-group--prepend": o?.hasPrepend.value,
					"v-list-group--fluid": e.fluid,
					"v-list-group--subgroup": e.subgroup,
					"v-list-group--open": n.value
				},
				e.class
			]),
			style: A(e.style)
		}, { default: () => [t.activator && K($_, { defaults: p.value }, { default: () => [K(jx, null, { default: () => [t.activator({
			props: d.value,
			isOpen: n.value
		})] })] }), K(_v, {
			transition: { component: X_ },
			disabled: !s.value
		}, { default: () => [l.value ? _r(G("div", {
			class: "v-list-group__items",
			role: "group",
			"aria-labelledby": a.value,
			inert: !n.value
		}, [t.default?.()]), [[Hc, n.value]]) : n.value && G("div", {
			class: "v-list-group__items",
			role: "group",
			"aria-labelledby": a.value
		}, [t.default?.()])] })] })), { isOpen: n };
	}
}), Px = Q({
	opacity: [Number, String],
	...Fm(),
	...F_()
}, "VListItemSubtitle"), Fx = $()({
	name: "VListItemSubtitle",
	props: Px(),
	setup(e, { slots: t }) {
		return uh(() => K(e.tag, {
			class: j(["v-list-item-subtitle", e.class]),
			style: A([{ "--v-list-item-subtitle-opacity": e.opacity }, e.style])
		}, t)), {};
	}
}), Ix = Ym("v-list-item-title"), Lx = Q({
	active: {
		type: Boolean,
		default: void 0
	},
	activeClass: String,
	activeColor: String,
	appendAvatar: String,
	appendIcon: fh,
	baseColor: String,
	disabled: Boolean,
	lines: [Boolean, String],
	link: {
		type: Boolean,
		default: void 0
	},
	nav: Boolean,
	prependAvatar: String,
	prependIcon: fh,
	ripple: {
		type: [Boolean, Object],
		default: !0
	},
	slim: Boolean,
	prependGap: [Number, String],
	subtitle: {
		type: [
			String,
			Number,
			Boolean
		],
		default: void 0
	},
	title: {
		type: [
			String,
			Number,
			Boolean
		],
		default: void 0
	},
	value: null,
	index: Number,
	tabindex: [Number, String],
	onClick: lp(),
	onClickOnce: lp(),
	...Cv(),
	...Fm(),
	...zv(),
	...ev(),
	...Tv(),
	...mv(),
	...Ny(),
	...F_(),
	...a_(),
	...Kv({ variant: "text" })
}, "VListItem"), Rx = $()({
	name: "VListItem",
	directives: { vRipple: ib },
	props: Lx(),
	emits: { click: (e) => !0 },
	setup(e, { attrs: t, slots: n, emit: r }) {
		let i = My(e, t), a = /* @__PURE__ */ N(), { activate: o, isActivated: s, select: c, isOpen: l, isSelected: u, isIndeterminate: d, isGroupActivator: f, root: p, parent: m, openOnSelect: h, scrollToActive: g, id: _ } = kx(X(() => e.value === void 0 ? i.href.value : e.value), () => e.disabled, !1), v = ux(), y = X(() => e.active !== !1 && (e.active || i.isActive?.value || (p.activatable.value ? s.value : u.value))), b = /* @__PURE__ */ L(() => e.link !== !1 && i.isLink.value), x = X(() => !!v && (p.selectable.value || p.activatable.value || e.value != null)), S = X(() => !e.disabled && e.link !== !1 && (e.link || i.isClickable.value || x.value)), C = X(() => v && v.navigationStrategy.value === "track" && e.index !== void 0 && v.trackingIndex.value === e.index), w = X(() => v ? b.value ? "link" : x.value ? "option" : "listitem" : void 0), T = X(() => {
			if (x.value) return v?.navigationStrategy.value === "track" && !p.selectable.value ? C.value : p.activatable.value ? s.value : p.selectable.value ? u.value : y.value;
		}), E = /* @__PURE__ */ L(() => e.rounded || e.nav), D = /* @__PURE__ */ L(() => e.color ?? e.activeColor), ee = /* @__PURE__ */ L(() => ({
			color: y.value ? D.value ?? e.baseColor : e.baseColor,
			variant: e.variant
		}));
		z(() => i.isActive?.value, (e) => {
			e && te();
		}), z(s, (e) => {
			e && g && a.value?.scrollIntoView({
				block: "nearest",
				behavior: "instant"
			});
		}), z(C, (e) => {
			e && a.value?.scrollIntoView({
				block: "nearest",
				behavior: "instant"
			});
		}), Zi(() => {
			i.isActive?.value && Zn(() => te());
		});
		function te() {
			m.value != null && p.open(m.value, !0), h(!0);
		}
		let { themeClasses: ne } = __(e), { borderClasses: O } = wv(e), { colorClasses: re, colorStyles: k, variantClasses: ie } = qv(ee), { densityClasses: ae } = Bv(e), { dimensionStyles: oe } = tv(e), { elevationClasses: se } = Ev(e), { roundedClasses: ce, roundedStyles: le } = hv(E), ue = /* @__PURE__ */ L(() => e.lines ? `v-list-item--${e.lines}-line` : void 0), de = /* @__PURE__ */ L(() => e.ripple !== void 0 && e.ripple && v?.filterable ? { keys: ["Enter"] } : e.ripple), fe = X(() => ({
			isActive: y.value,
			select: c,
			isOpen: l.value,
			isSelected: u.value,
			isIndeterminate: d.value,
			isDisabled: e.disabled
		}));
		function pe(t) {
			r("click", t), !["INPUT", "TEXTAREA"].includes(t.target?.tagName) && S.value && (i.navigate.value?.(t), !f && (p.activatable.value ? o(!s.value, t) : (p.selectable.value || e.value != null && !b.value) && c(!u.value, t)));
		}
		function A(e) {
			let t = e.target;
			["INPUT", "TEXTAREA"].includes(t.tagName) || e.currentTarget?.getAttribute("role") !== "treeitem" && (e.key === "Enter" || e.key === " " && !v?.filterable) && (e.preventDefault(), e.stopPropagation(), e.target.dispatchEvent(new MouseEvent("click", e)));
		}
		return uh(() => {
			let t = b.value ? "a" : e.tag, r = n.title || e.title != null, o = n.subtitle || e.subtitle != null, s = !!(e.appendAvatar || e.appendIcon || n.append), c = !!(e.prependAvatar || e.prependIcon || n.prepend);
			return v?.updateHasPrepend(c), e.activeColor && ju("active-color", ["color", "base-color"]), _r(K(t, Y(i.linkProps, {
				ref: a,
				id: e.index !== void 0 && v ? `v-list-item-${v.uid}-${e.index}` : void 0,
				class: [
					"v-list-item",
					{
						"v-list-item--active": y.value,
						"v-list-item--disabled": e.disabled,
						"v-list-item--link": S.value,
						"v-list-item--nav": e.nav,
						"v-list-item--prepend": !c && v?.hasPrepend.value,
						"v-list-item--slim": e.slim,
						"v-list-item--focus-visible": C.value,
						[`${e.activeClass}`]: e.activeClass && y.value
					},
					ne.value,
					O.value,
					re.value,
					ae.value,
					se.value,
					ue.value,
					ce.value,
					ie.value,
					e.class
				],
				style: [
					{ "--v-list-prepend-gap": Z(e.prependGap) },
					k.value,
					oe.value,
					le.value,
					e.style
				],
				tabindex: e.tabindex ?? (S.value ? v ? -2 : 0 : void 0),
				"aria-selected": T.value,
				role: w.value,
				onClick: (S.value || e.onClick || e.onClickOnce) && pe,
				onKeydown: S.value && !b.value && A
			}), { default: () => [
				Gv(S.value || y.value, "v-list-item"),
				c && G("div", {
					key: "prepend",
					class: "v-list-item__prepend"
				}, [n.prepend ? K($_, {
					key: "prepend-defaults",
					defaults: {
						VAvatar: {
							density: e.density,
							image: e.prependAvatar
						},
						VIcon: {
							density: e.density,
							icon: e.prependIcon
						},
						VListItemAction: { start: !0 },
						VCheckboxBtn: { density: e.density }
					}
				}, { default: () => [n.prepend?.(fe.value)] }) : G(V, null, [e.prependAvatar && K(yb, {
					key: "prepend-avatar",
					density: e.density,
					image: e.prependAvatar
				}, null), e.prependIcon && K(sy, {
					key: "prepend-icon",
					density: e.density,
					icon: e.prependIcon
				}, null)]), G("div", { class: "v-list-item__spacer" }, null)]),
				G("div", {
					class: "v-list-item__content",
					"data-no-activator": ""
				}, [
					r && K(Ix, { key: "title" }, { default: () => [n.title?.({ title: e.title }) ?? M(e.title)] }),
					o && K(Fx, { key: "subtitle" }, { default: () => [n.subtitle?.({ subtitle: e.subtitle }) ?? M(e.subtitle)] }),
					n.default?.(fe.value)
				]),
				s && G("div", {
					key: "append",
					class: "v-list-item__append"
				}, [n.append ? K($_, {
					key: "append-defaults",
					defaults: {
						VAvatar: {
							density: e.density,
							image: e.appendAvatar
						},
						VIcon: {
							density: e.density,
							icon: e.appendIcon
						},
						VListItemAction: { end: !0 },
						VCheckboxBtn: { density: e.density }
					}
				}, { default: () => [n.append?.(fe.value)] }) : G(V, null, [e.appendIcon && K(sy, {
					key: "append-icon",
					density: e.density,
					icon: e.appendIcon
				}, null), e.appendAvatar && K(yb, {
					key: "append-avatar",
					density: e.density,
					image: e.appendAvatar
				}, null)]), G("div", { class: "v-list-item__spacer" }, null)])
			] }), [[ib, S.value && de.value]]);
		}), {
			activate: o,
			isActivated: s,
			isGroupActivator: f,
			isSelected: u,
			list: v,
			select: c,
			root: p,
			id: _,
			link: i
		};
	}
}), zx = Q({
	color: String,
	inset: Boolean,
	sticky: Boolean,
	title: String,
	...Fm(),
	...F_()
}, "VListSubheader"), Bx = $()({
	name: "VListSubheader",
	props: zx(),
	setup(e, { slots: t }) {
		let { textColorClasses: n, textColorStyles: r } = ov(() => e.color);
		return uh(() => {
			let i = !!(t.default || e.title);
			return K(e.tag, {
				class: j([
					"v-list-subheader",
					{
						"v-list-subheader--inset": e.inset,
						"v-list-subheader--sticky": e.sticky
					},
					n.value,
					e.class
				]),
				style: A([{ textColorStyles: r }, e.style])
			}, { default: () => [i && G("div", { class: "v-list-subheader__text" }, [t.default?.() ?? e.title])] });
		}), {};
	}
}), Vx = Q({
	items: Array,
	returnObject: Boolean
}, "VListChildren"), Hx = $()({
	name: "VListChildren",
	props: Vx(),
	setup(e, { slots: t }) {
		return lx(), () => t.default?.() ?? e.items?.map(({ children: n, props: r, type: i, raw: a }, o) => {
			if (i === "divider") return t.divider?.({ props: r }) ?? K(ox, r, null);
			if (i === "subheader") return t.subheader?.({ props: r }) ?? K(Bx, r, null);
			let s = {
				subtitle: t.subtitle ? (e) => t.subtitle?.({
					...e,
					item: a
				}) : void 0,
				prepend: t.prepend ? (e) => t.prepend?.({
					...e,
					item: a
				}) : void 0,
				append: t.append ? (e) => t.append?.({
					...e,
					item: a
				}) : void 0,
				title: t.title ? (e) => t.title?.({
					...e,
					item: a
				}) : void 0
			}, c = Nx.filterProps(r);
			return n ? K(Nx, Y(c, {
				value: e.returnObject ? a : r?.value,
				rawId: r?.value
			}), {
				activator: ({ props: n }) => {
					let i = Y(r, n, { value: e.returnObject ? a : r.value });
					return t.header ? t.header({ props: i }) : K(Rx, Y(i, { index: o }), s);
				},
				default: () => K(Hx, {
					items: n,
					returnObject: e.returnObject
				}, t)
			}) : t.item ? t.item({ props: {
				...r,
				index: o
			} }) : K(Rx, Y(r, {
				index: o,
				value: e.returnObject ? a : r.value
			}), s);
		});
	}
}), Ux = Q({
	items: {
		type: Array,
		default: () => []
	},
	itemTitle: {
		type: [
			String,
			Array,
			Function
		],
		default: "title"
	},
	itemValue: {
		type: [
			String,
			Array,
			Function
		],
		default: "value"
	},
	itemChildren: {
		type: [
			Boolean,
			String,
			Array,
			Function
		],
		default: "children"
	},
	itemProps: {
		type: [
			Boolean,
			String,
			Array,
			Function
		],
		default: "props"
	},
	itemType: {
		type: [
			Boolean,
			String,
			Array,
			Function
		],
		default: "type"
	},
	returnObject: Boolean,
	valueComparator: Function
}, "list-items"), Wx = /* @__PURE__ */ new Set([
	"item",
	"divider",
	"subheader"
]);
function Gx(e, t) {
	let n = Mf(t, e.itemTitle, t), r = Mf(t, e.itemValue, n), i = Mf(t, e.itemChildren), a = e.itemProps === !0 ? /* @__PURE__ */ Uu(t) ? "children" in t ? Hf(t, ["children"]) : t : void 0 : Mf(t, e.itemProps), o = Mf(t, e.itemType, "item");
	Wx.has(o) || (o = "item");
	let s = {
		title: n,
		value: r,
		...a
	};
	return {
		type: o,
		title: String(s.title ?? ""),
		value: s.value,
		props: s,
		children: o === "item" && Array.isArray(i) ? Kx(e, i) : void 0,
		raw: t
	};
}
Gx.neededProps = [
	"itemTitle",
	"itemValue",
	"itemChildren",
	"itemProps",
	"itemType"
];
function Kx(e, t) {
	let n = Bf(e, Gx.neededProps), r = [];
	for (let e of t) r.push(Gx(n, e));
	return r;
}
function qx(e) {
	let t = X(() => Kx(e, e.items)), n = X(() => t.value.some((e) => /* @__PURE__ */ Ku(e.value))), r = /* @__PURE__ */ P(/* @__PURE__ */ new Map()), i = /* @__PURE__ */ P([]);
	wr(() => {
		let e = t.value, n = /* @__PURE__ */ new Map(), a = [];
		for (let t = 0; t < e.length; t++) {
			let r = e[t];
			if (wp(r.value) || /* @__PURE__ */ Ku(r.value)) {
				let e = n.get(r.value);
				e || (e = [], n.set(r.value, e)), e.push(r);
			} else a.push(r);
		}
		r.value = n, i.value = a;
	});
	function a(a) {
		let o = r.value, s = t.value, c = i.value, l = n.value, u = e.returnObject, d = !!e.valueComparator, f = e.valueComparator || Qm, p = Bf(e, Gx.neededProps), m = [];
		main: for (let e of a) {
			if (!l && /* @__PURE__ */ Ku(e)) continue;
			if (u && /* @__PURE__ */ Bu(e)) {
				m.push(Gx(p, e));
				continue;
			}
			let t = o.get(e);
			if (d || !t) {
				for (let t of d ? s : c) if (f(e, t.value)) {
					m.push(t);
					continue main;
				}
				m.push(Gx(p, e));
			} else m.push(...t);
		}
		return m;
	}
	function o(t) {
		return e.returnObject ? t.map(({ raw: e }) => e) : t.map(({ value: e }) => e);
	}
	return {
		items: t,
		transformIn: a,
		transformOut: o
	};
}
// node_modules/vuetify/lib/components/VList/VList.js
var Jx = /* @__PURE__ */ new Set([
	"item",
	"divider",
	"subheader"
]);
function Yx(e, t) {
	let n = wp(t) ? t : Mf(t, e.itemTitle), r = wp(t) ? t : Mf(t, e.itemValue, void 0), i = Mf(t, e.itemChildren), a = e.itemProps === !0 ? Hf(t, ["children"]) : Mf(t, e.itemProps), o = Mf(t, e.itemType, "item");
	Jx.has(o) || (o = "item");
	let s = {
		title: n,
		value: r,
		...a
	};
	return {
		type: o,
		title: s.title,
		value: s.value,
		props: s,
		children: o === "item" && i ? Xx(e, i) : void 0,
		raw: t
	};
}
function Xx(e, t) {
	let n = [];
	for (let r of t) n.push(Yx(e, r));
	return n;
}
function Zx(e) {
	return { items: X(() => Xx(e, e.items)) };
}
var Qx = Q({
	baseColor: String,
	activeColor: String,
	activeClass: String,
	bgColor: String,
	disabled: Boolean,
	filterable: Boolean,
	expandIcon: fh,
	collapseIcon: fh,
	lines: {
		type: [Boolean, String],
		default: "one"
	},
	slim: Boolean,
	prependGap: [Number, String],
	indent: [Number, String],
	nav: Boolean,
	navigationStrategy: {
		type: String,
		default: "focus"
	},
	navigationIndex: Number,
	"onClick:open": lp(),
	"onClick:select": lp(),
	"onUpdate:opened": lp(),
	...Dx({
		selectStrategy: "single-leaf",
		openStrategy: "list"
	}),
	...Cv(),
	...Fm(),
	...zv(),
	...ev(),
	...Tv(),
	...Ux(),
	...mv(),
	...F_(),
	...a_(),
	...Kv({ variant: "text" })
}, "VList"), $x = $()({
	name: "VList",
	props: Qx(),
	emits: {
		"update:selected": (e) => !0,
		"update:activated": (e) => !0,
		"update:opened": (e) => !0,
		"update:navigationIndex": (e) => !0,
		"click:open": (e) => !0,
		"click:activate": (e) => !0,
		"click:select": (e) => !0
	},
	setup(e, { attrs: t, slots: n, emit: r }) {
		let { items: i } = Zx(e), { themeClasses: a } = __(e), { backgroundColorClasses: o, backgroundColorStyles: s } = sv(() => e.bgColor), { borderClasses: c } = wv(e), { densityClasses: l } = Bv(e), { dimensionStyles: u } = tv(e), { elevationClasses: d } = Ev(e), { roundedClasses: f, roundedStyles: p } = hv(e), { children: m, open: h, parents: g, select: _, getPath: v } = Ox(e, {
			items: i,
			returnObject: /* @__PURE__ */ L(() => e.returnObject),
			scrollToActive: /* @__PURE__ */ L(() => e.navigationStrategy === "track"),
			valueComparator: /* @__PURE__ */ L(() => e.valueComparator)
		}), y = /* @__PURE__ */ L(() => e.lines ? `v-list--${e.lines}-line` : void 0), b = /* @__PURE__ */ L(() => e.activeColor), x = /* @__PURE__ */ L(() => e.baseColor), S = /* @__PURE__ */ L(() => e.color), C = /* @__PURE__ */ L(() => e.selectable || e.activatable), w = wh(e, "navigationIndex", -1, (e) => e ?? -1), T = oi(), E = /* @__PURE__ */ L(() => e.navigationStrategy === "track" && i.value[w.value]?.type === "item" ? `v-list-item-${T}-${w.value}` : void 0);
		lx({
			filterable: e.filterable,
			trackingIndex: w,
			navigationStrategy: /* @__PURE__ */ L(() => e.navigationStrategy),
			uid: T
		}), z(i, () => {
			e.navigationStrategy === "track" && (w.value = -1);
		}), Um({
			VListGroup: {
				activeColor: b,
				baseColor: x,
				color: S,
				expandIcon: /* @__PURE__ */ L(() => e.expandIcon),
				collapseIcon: /* @__PURE__ */ L(() => e.collapseIcon)
			},
			VListItem: {
				activeClass: /* @__PURE__ */ L(() => e.activeClass),
				activeColor: b,
				baseColor: x,
				color: S,
				density: /* @__PURE__ */ L(() => e.density),
				disabled: /* @__PURE__ */ L(() => e.disabled),
				lines: /* @__PURE__ */ L(() => e.lines),
				nav: /* @__PURE__ */ L(() => e.nav),
				slim: /* @__PURE__ */ L(() => e.slim),
				variant: /* @__PURE__ */ L(() => e.variant),
				tabindex: /* @__PURE__ */ L(() => e.navigationStrategy === "track" ? -1 : void 0)
			}
		});
		let D = /* @__PURE__ */ P(!1), ee = /* @__PURE__ */ N();
		function te(e) {
			D.value = !0;
		}
		function ne(e) {
			D.value = !1;
		}
		function O(t) {
			e.navigationStrategy === "track" ? ~w.value || (w.value = ie("first")) : !D.value && !(t.relatedTarget && ee.value?.contains(t.relatedTarget)) && se();
		}
		function re() {
			e.navigationStrategy === "track" && (w.value = -1);
		}
		function k(e) {
			switch (e) {
				case "ArrowDown": return "next";
				case "ArrowUp": return "prev";
				case "Home": return "first";
				case "End": return "last";
				default: return null;
			}
		}
		function ie(e) {
			let t = i.value.length;
			if (t === 0) return -1;
			let n;
			e === "first" ? n = 0 : e === "last" ? n = t - 1 : (n = w.value + (e === "next" ? 1 : -1), n < 0 && (n = t - 1), n >= t && (n = 0));
			let r = n, a = 0;
			for (; a < t;) {
				let o = i.value[n];
				if (o && o.type !== "divider" && o.type !== "subheader") return n;
				if (n += e === "next" || e === "first" ? 1 : -1, n < 0 && (n = t - 1), n >= t && (n = 0), n === r) return -1;
				a++;
			}
			return -1;
		}
		function ae(t) {
			let n = t.target;
			if (!ee.value || n.tagName === "INPUT" && ["Home", "End"].includes(t.key) || n.tagName === "TEXTAREA") return;
			let r = k(t.key);
			if (r !== null) {
				if (t.preventDefault(), e.navigationStrategy === "track") {
					let e = ie(r);
					e !== -1 && (w.value = e);
				} else {
					se(r, { preventScroll: !0 });
					let e = pp();
					e && ee.value?.contains(e) && e.scrollIntoView({ block: "nearest" });
				}
			}
		}
		function oe(e) {
			D.value = !0;
		}
		function se(e, t) {
			if (ee.value) return hp(ee.value, e, t);
		}
		return uh(() => {
			let r = e.indent ?? (e.prependGap ? Number(e.prependGap) + 24 : void 0), m = C.value ? t.ariaMultiselectable ?? !String(e.selectStrategy).startsWith("single-") : void 0;
			return K(e.tag, {
				ref: ee,
				class: j([
					"v-list",
					{
						"v-list--disabled": e.disabled,
						"v-list--nav": e.nav,
						"v-list--slim": e.slim
					},
					a.value,
					o.value,
					c.value,
					l.value,
					d.value,
					y.value,
					f.value,
					e.class
				]),
				style: A([
					{
						"--v-list-indent": Z(r),
						"--v-list-group-prepend": r ? "0px" : void 0,
						"--v-list-prepend-gap": Z(e.prependGap)
					},
					s.value,
					u.value,
					p.value,
					e.style
				]),
				tabindex: e.disabled || D.value ? -1 : 0,
				role: C.value ? "listbox" : "list",
				"aria-activedescendant": E.value,
				"aria-multiselectable": m,
				onFocusin: te,
				onFocusout: ne,
				onFocus: O,
				onBlur: re,
				onKeydown: ae,
				onMousedown: oe
			}, { default: () => [K(Hx, {
				items: i.value,
				returnObject: e.returnObject
			}, n)] });
		}), {
			open: h,
			select: _,
			focus: se,
			children: m,
			parents: g,
			getPath: v,
			navigationIndex: w,
			activeDescendant: E
		};
	}
}), eS = Symbol.for("vuetify:v-menu");
// node_modules/vuetify/lib/components/VOverlay/util/point.js
function tS(e, t) {
	return {
		x: e.x + t.x,
		y: e.y + t.y
	};
}
function nS(e, t) {
	return {
		x: e.x - t.x,
		y: e.y - t.y
	};
}
function rS(e, t) {
	if (e.side === "top" || e.side === "bottom") {
		let { side: n, align: r } = e;
		return tS({
			x: r === "left" ? 0 : r === "center" ? t.width / 2 : r === "right" ? t.width : r,
			y: n === "top" ? 0 : n === "bottom" ? t.height : n
		}, t);
	}
	if (e.side === "left" || e.side === "right") {
		let { side: n, align: r } = e;
		return tS({
			x: n === "left" ? 0 : n === "right" ? t.width : n,
			y: r === "top" ? 0 : r === "center" ? t.height / 2 : r === "bottom" ? t.height : r
		}, t);
	}
	return tS({
		x: t.width / 2,
		y: t.height / 2
	}, t);
}
// node_modules/vuetify/lib/components/VOverlay/locationStrategies.js
var iS = {
	static: cS,
	connected: dS
}, aS = Q({
	locationStrategy: {
		type: [String, Function],
		default: "static",
		validator: (e) => /* @__PURE__ */ zu(e) || e in iS
	},
	location: String,
	origin: {
		type: String,
		default: "auto"
	},
	offset: [
		Number,
		String,
		Array
	],
	stickToTarget: Boolean,
	viewportMargin: {
		type: [Number, String],
		default: 12
	}
}, "VOverlay-location-strategies");
function oS(e, t) {
	let n = /* @__PURE__ */ N({}), r = /* @__PURE__ */ N();
	Cf && Ch(() => !!(t.isActive.value && e.locationStrategy), (s) => {
		z(() => e.locationStrategy, s), Fe(() => {
			window.removeEventListener("resize", i), visualViewport?.removeEventListener("resize", a), visualViewport?.removeEventListener("scroll", o), r.value = void 0, t.isActive.value && (n.value = {});
		}), window.addEventListener("resize", i, { passive: !0 }), visualViewport?.addEventListener("resize", a, { passive: !0 }), visualViewport?.addEventListener("scroll", o, { passive: !0 }), /* @__PURE__ */ zu(e.locationStrategy) ? r.value = e.locationStrategy(t, e, n)?.updateLocation : r.value = iS[e.locationStrategy](t, e, n)?.updateLocation;
	});
	function i(e) {
		r.value?.(e);
	}
	function a(e) {
		r.value?.(e);
	}
	function o(e) {
		r.value?.(e);
	}
	return {
		contentStyles: n,
		updateLocation: r
	};
}
function sS(e) {
	if (!e) return;
	let t = e.includes(" ") ? e : `${e} center`, n = "center", r = "center", i = {
		left: "start",
		start: "start",
		right: "end",
		end: "end"
	}, a = {
		top: "start",
		bottom: "end"
	};
	for (let e of t.split(" ")) e in i ? n = i[e] : e in a && (r = a[e]);
	return {
		[`v-overlay--justify-${n}`]: !0,
		[`v-overlay--align-${r}`]: !0
	};
}
function cS(e, t, n) {
	function r() {
		if (t.origin !== "auto" && t.origin !== "overlap") {
			let { side: r, align: i } = kp(t.origin, e.isRtl.value);
			n.value = { transformOrigin: `${r} ${i}` };
		} else n.value = {};
	}
	return z([() => t.origin, e.isRtl], r, { immediate: !0 }), { updateLocation: () => {} };
}
function lS(e, t, n) {
	let r = document.createElement("div");
	r.style.position = "absolute", r.style.visibility = "hidden", r.style[n ? "width" : "height"] = e, t.appendChild(r);
	let i = n ? r.offsetWidth : r.offsetHeight;
	return t.removeChild(r), i > 0 ? i : Infinity;
}
function uS(e, t) {
	let n = zp(e), r = getComputedStyle(e);
	function i(t) {
		return e.style[t] && parseFloat(r[t]) || 0;
	}
	return t ? n.x += i("right") : n.x -= i("left"), n.y -= i("top"), n;
}
function dS(e, t, n) {
	(Array.isArray(e.target.value) || lh(e.target.value)) && Object.assign(n.value, {
		position: "fixed",
		top: 0,
		[e.isRtl.value ? "right" : "left"]: 0
	});
	let { preferredAnchor: r, preferredOrigin: i } = op(() => {
		let n = kp(t.location ?? "bottom", e.isRtl.value), r = t.origin === "overlap" ? n : t.origin === "auto" ? jp(n) : kp(t.origin, e.isRtl.value);
		return n.side === r.side && n.align === Mp(r).align ? {
			preferredAnchor: Np(n),
			preferredOrigin: Np(r)
		} : {
			preferredAnchor: n,
			preferredOrigin: r
		};
	}), [a, o, s, c] = [
		"minWidth",
		"minHeight",
		"maxWidth",
		"maxHeight"
	].map((n) => {
		let r = n.endsWith("Width");
		return () => {
			let i = t[n];
			if (i == null) return Infinity;
			let a = e.contentEl.value?.parentElement ?? document.documentElement;
			if (/* @__PURE__ */ Vu(i) || /^-?[\d.]+(?:px)?$/.test(i.trim())) return parseFloat(i);
			if (i.endsWith("%")) {
				let e = Rp(a);
				return parseFloat(i) * (r ? e.width : e.height) / 100;
			}
			return lS(i, a, r);
		};
	}), l = X(() => {
		if (Array.isArray(t.offset)) return t.offset;
		if (/* @__PURE__ */ Bu(t.offset)) {
			let e = t.offset.split(" ").map(parseFloat);
			return e.length < 2 && e.push(0), e;
		}
		return /* @__PURE__ */ Vu(t.offset) ? [t.offset, 0] : [0, 0];
	}), u = !1, d = -1, f = new ap(4), p = new ResizeObserver(() => {
		if (!u) return;
		if (requestAnimationFrame((e) => {
			e !== d && f.clear(), requestAnimationFrame((e) => {
				d = e;
			});
		}), f.isFull) {
			let e = f.values();
			if (Qm(e.at(-1), e.at(-3)) && !Qm(e.at(-1), e.at(-2))) return;
		}
		let e = h();
		e && f.push(e.flipped);
	}), m = new Fp({
		x: 0,
		y: 0,
		width: 0,
		height: 0
	});
	z(e.target, (e, t) => {
		t && !Array.isArray(t) && p.unobserve(t), Array.isArray(e) ? Qm(e, t) || h() : e && p.observe(e);
	}, { immediate: !0 }), z(e.contentEl, (e, t) => {
		t && p.unobserve(t), e && p.observe(e);
	}, { immediate: !0 }), Fe(() => {
		p.disconnect();
	});
	function h() {
		if (u = !1, requestAnimationFrame(() => u = !0), !e.target.value || !e.contentEl.value) return;
		(Array.isArray(e.target.value) || e.target.value.offsetParent || e.target.value.getClientRects().length) && (m = Lp(e.target.value));
		let d = uS(e.contentEl.value, e.isRtl.value), f = oh(e.contentEl.value), p = Number(t.viewportMargin), h = a(), g = o(), _ = s(), v = c();
		f.length || (f.push(document.documentElement), e.contentEl.value.style.top && e.contentEl.value.style[e.isRtl.value ? "right" : "left"] || (d.x -= parseFloat(document.documentElement.style.getPropertyValue("--v-body-scroll-x") || 0), d.y -= parseFloat(document.documentElement.style.getPropertyValue("--v-body-scroll-y") || 0)));
		let y = f.reduce((e, t) => {
			let n = Rp(t);
			return e ? new Fp({
				x: Math.max(e.left, n.left),
				y: Math.max(e.top, n.top),
				width: Math.min(e.right, n.right) - Math.max(e.left, n.left),
				height: Math.min(e.bottom, n.bottom) - Math.max(e.top, n.top)
			}) : n;
		}, void 0);
		t.stickToTarget ? (y.x += Math.min(p, m.x), y.y += Math.min(p, m.y), y.width = Math.max(y.width - p * 2, m.x + m.width - p), y.height = Math.max(y.height - p * 2, m.y + m.height - p)) : (y.x += p, y.y += p, y.width -= p * 2, y.height -= p * 2);
		let b = {
			anchor: r.value,
			origin: i.value
		};
		function x(e) {
			let t = new Fp(d), { x: n, y: r } = nS(rS(e.anchor, m), rS(e.origin, t));
			switch (e.anchor.side) {
				case "top":
					r -= l.value[0];
					break;
				case "bottom":
					r += l.value[0];
					break;
				case "left":
					n -= l.value[0];
					break;
				case "right": n += l.value[0];
			}
			switch (e.anchor.align) {
				case "top":
					r -= l.value[1];
					break;
				case "bottom":
					r += l.value[1];
					break;
				case "left":
					n -= l.value[1];
					break;
				case "right": n += l.value[1];
			}
			return t.x += n, t.y += r, t.width = Math.min(t.width, _), t.height = Math.min(t.height, v), {
				overflows: Ip(t, y),
				x: n,
				y: r
			};
		}
		let S = 0, C = 0, w = {
			x: 0,
			y: 0
		}, T = {
			x: !1,
			y: !1
		}, E = -1;
		for (;;) {
			if (E++ > 10) {
				Au("Infinite loop detected in connectedLocationStrategy");
				break;
			}
			let { x: e, y: t, overflows: n } = x(b);
			S += e, C += t, d.x += e, d.y += t;
			{
				let e = Pp(b.anchor), t = n.x.before || n.x.after, r = n.y.before || n.y.after, i = !1;
				if (["x", "y"].forEach((a) => {
					if (a === "x" && t && !T.x || a === "y" && r && !T.y) {
						let t = {
							anchor: { ...b.anchor },
							origin: { ...b.origin }
						}, r = a === "x" ? e === "y" ? Mp : jp : e === "y" ? jp : Mp;
						t.anchor = r(t.anchor), t.origin = r(t.origin);
						let { overflows: o } = x(t);
						(o[a].before <= n[a].before && o[a].after <= n[a].after || o[a].before + o[a].after < (n[a].before + n[a].after) / 2) && (b = t, i = T[a] = !0);
					}
				}), i) continue;
			}
			n.x.before && (S += n.x.before, d.x += n.x.before), n.x.after && (S -= n.x.after, d.x -= n.x.after), n.y.before && (C += n.y.before, d.y += n.y.before), n.y.after && (C -= n.y.after, d.y -= n.y.after);
			{
				let e = Ip(d, y);
				w.x = y.width - e.x.before - e.x.after, w.y = y.height - e.y.before - e.y.after, S += e.x.before, d.x += e.x.before, C += e.y.before, d.y += e.y.before;
			}
			break;
		}
		let D = Pp(b.anchor), ee = t.origin !== "auto" && t.origin !== "overlap" ? kp(t.origin, e.isRtl.value) : b.origin;
		return Object.assign(n.value, {
			"--v-overlay-anchor-origin": `${b.anchor.side} ${b.anchor.align}`,
			transformOrigin: `${ee.side} ${ee.align}`,
			top: Z(fS(C)),
			left: e.isRtl.value ? void 0 : Z(fS(S)),
			right: e.isRtl.value ? Z(fS(-S)) : void 0,
			minWidth: Z(D === "y" ? Math.min(h, m.width) : h),
			maxWidth: Z(pS(Yf(w.x, h === Infinity ? 0 : h, _))),
			maxHeight: Z(pS(Yf(w.y, g === Infinity ? 0 : g, v)))
		}), {
			available: w,
			contentBox: d,
			flipped: T
		};
	}
	return z(() => [
		r.value,
		i.value,
		t.origin,
		t.offset,
		t.minWidth,
		t.minHeight,
		t.maxWidth,
		t.maxHeight
	], () => h()), Zn(() => {
		let e = h();
		if (!e) return;
		let { available: t, contentBox: n } = e;
		n.height > t.y && requestAnimationFrame(() => {
			h(), requestAnimationFrame(() => {
				h();
			});
		});
	}), { updateLocation: h };
}
function fS(e) {
	return Math.round(e * devicePixelRatio) / devicePixelRatio;
}
function pS(e) {
	return Math.ceil(e * devicePixelRatio) / devicePixelRatio;
}
// node_modules/vuetify/lib/components/VOverlay/requestNewFrame.js
var mS = !0, hS = [];
function gS(e) {
	!mS || hS.length ? (hS.push(e), vS()) : (mS = !1, e(), vS());
}
var _S = -1;
function vS() {
	cancelAnimationFrame(_S), _S = requestAnimationFrame(() => {
		let e = hS.shift();
		e && e(), hS.length ? vS() : mS = !0;
	});
}
// node_modules/vuetify/lib/components/VOverlay/scrollStrategies.js
var yS = {
	none: null,
	close: SS,
	block: CS,
	reposition: wS
}, bS = Q({ scrollStrategy: {
	type: [String, Function],
	default: "block",
	validator: (e) => /* @__PURE__ */ zu(e) || e in yS
} }, "VOverlay-scroll-strategies");
function xS(e, t) {
	if (!Cf) return;
	let n;
	wr(async () => {
		n?.stop(), t.isActive.value && e.scrollStrategy && (n = Ne(), await new Promise((e) => setTimeout(e)), n.active && n.run(() => {
			/* @__PURE__ */ zu(e.scrollStrategy) ? e.scrollStrategy(t, e, n) : yS[e.scrollStrategy]?.(t, e, n);
		}));
	}), Fe(() => {
		n?.stop();
	});
}
function SS(e) {
	function t(t) {
		e.isActive.value = !1;
	}
	ES(TS(e.target.value, e.contentEl.value), t);
}
function CS(e, t) {
	let n = e.root.value?.offsetParent, r = TS(e.target.value, e.contentEl.value), i = [.../* @__PURE__ */ new Set([...oh(r, t.contained ? n : void 0), ...oh(e.contentEl.value, t.contained ? n : void 0)])].filter((e) => !e.classList.contains("v-overlay-scroll-blocked")), a = window.innerWidth - document.documentElement.offsetWidth, o = ((e) => sh(e) && e)(n || document.documentElement);
	o && e.root.value.classList.add("v-overlay--scroll-blocked"), i.forEach((e, t) => {
		e.style.setProperty("--v-body-scroll-x", Z(-e.scrollLeft)), e.style.setProperty("--v-body-scroll-y", Z(-e.scrollTop)), (e !== document.documentElement || getComputedStyle(e).overflowY !== "scroll") && e.style.setProperty("--v-scrollbar-offset", Z(a)), e.classList.add("v-overlay-scroll-blocked");
	}), Fe(() => {
		i.forEach((e, t) => {
			let n = parseFloat(e.style.getPropertyValue("--v-body-scroll-x")), r = parseFloat(e.style.getPropertyValue("--v-body-scroll-y")), i = e.style.scrollBehavior;
			e.style.scrollBehavior = "auto", e.style.removeProperty("--v-body-scroll-x"), e.style.removeProperty("--v-body-scroll-y"), e.style.removeProperty("--v-scrollbar-offset"), e.classList.remove("v-overlay-scroll-blocked"), e.scrollLeft = -n, e.scrollTop = -r, e.style.scrollBehavior = i;
		}), o && e.root.value.classList.remove("v-overlay--scroll-blocked");
	});
}
function wS(e, t, n) {
	let r = !1, i = -1, a = -1;
	function o(t) {
		gS(() => {
			let n = performance.now();
			e.updateLocation.value?.(t), r = (performance.now() - n) / (1e3 / 60) > 2;
		});
	}
	a = (typeof requestIdleCallback > "u" ? (e) => e() : requestIdleCallback)(() => {
		n.run(() => {
			ES(TS(e.target.value, e.contentEl.value), (e) => {
				r ? (cancelAnimationFrame(i), i = requestAnimationFrame(() => {
					i = requestAnimationFrame(() => {
						o(e);
					});
				})) : o(e);
			});
		});
	}), Fe(() => {
		typeof cancelIdleCallback < "u" && cancelIdleCallback(a), cancelAnimationFrame(i);
	});
}
function TS(e, t) {
	return Array.isArray(e) ? document.elementsFromPoint(...e).find((e) => !t?.contains(e)) : e ?? t;
}
function ES(e, t) {
	let n = [document, ...oh(e)];
	n.forEach((e) => {
		e.addEventListener("scroll", t, { passive: !0 });
	}), Fe(() => {
		n.forEach((e) => {
			e.removeEventListener("scroll", t);
		});
	});
}
// node_modules/vuetify/lib/composables/delay.js
var DS = Q({
	closeDelay: [Number, String],
	openDelay: [Number, String]
}, "delay");
function OS(e, t) {
	let n = () => {};
	function r(r, i) {
		n?.();
		let a = r ? e.openDelay : e.closeDelay, o = Math.max(i?.minDelay ?? 0, Number(a ?? 0));
		return new Promise((e) => {
			n = xp(o, () => {
				t?.(r), e(r);
			});
		});
	}
	function i() {
		return r(!0);
	}
	function a(e) {
		return r(!1, e);
	}
	return {
		clearDelay: n,
		runOpenDelay: i,
		runCloseDelay: a
	};
}
// node_modules/vuetify/lib/directives/touch-hold/index.js
function kS(e) {
	e.style.setProperty("-webkit-touch-callout", "none");
}
var AS = ["-webkit-user-select", "user-select"];
function jS(e) {
	let t = AS.map((t) => e.style.getPropertyValue(t));
	return AS.forEach((t) => e.style.setProperty(t, "none")), () => AS.forEach((n, r) => t[r] ? e.style.setProperty(n, t[r]) : e.style.removeProperty(n));
}
var MS = /* @__PURE__ */ new WeakSet();
function NS(e) {
	let t = -1, n = !1, r = !1, i, a = {
		options: e,
		onTouchstart: o,
		onMousedown: s,
		cancel: m
	};
	function o(e) {
		if (m(), n = !1, e.touches.length > 1 || MS.has(e)) return;
		MS.add(e);
		let r = e.currentTarget, { clientX: o, clientY: s } = e.touches[0], d = e.target;
		i = {
			el: r,
			x: o,
			y: s,
			unlock: jS(r),
			detach: () => {
				d.removeEventListener("touchmove", l), d.removeEventListener("touchend", u), d.removeEventListener("touchcancel", u), window.removeEventListener("contextmenu", p, { capture: !0 });
			}
		}, d.addEventListener("touchmove", l, { passive: !0 }), d.addEventListener("touchend", u, { passive: !1 }), d.addEventListener("touchcancel", u), window.addEventListener("contextmenu", p, { capture: !0 }), t = window.setTimeout(() => c(e, !0), a.options.duration ?? 500);
	}
	function s(e) {
		m(), n = !1, !(e.button !== 0 || MS.has(e)) && (MS.add(e), i = {
			el: e.currentTarget,
			x: e.clientX,
			y: e.clientY,
			detach: () => {
				window.removeEventListener("mousemove", d), window.removeEventListener("click", f, { capture: !0 });
			}
		}, window.addEventListener("mousemove", d, { passive: !0 }), window.addEventListener("click", f, { capture: !0 }), t = window.setTimeout(() => c(e, !1), a.options.duration ?? 500));
	}
	function c(e, o) {
		clearTimeout(t), n = !0, getSelection()?.removeAllRanges(), r = !0;
		try {
			a.options.handler({
				originalEvent: e,
				touch: o,
				target: i.el,
				clientX: i.x,
				clientY: i.y
			});
		} finally {
			r = !1;
		}
	}
	function l(e) {
		if (!i || n) return;
		let { clientX: t, clientY: r } = e.touches[0];
		(e.touches.length > 1 || Math.hypot(t - i.x, r - i.y) > 10) && m();
	}
	function u(e) {
		n && e.cancelable && e.preventDefault(), m();
	}
	function d(e) {
		i && !n && Math.hypot(e.clientX - i.x, e.clientY - i.y) > 10 && m();
	}
	function f(e) {
		n && (e.preventDefault(), e.stopImmediatePropagation()), m();
	}
	function p(e) {
		!r && i?.el.contains(e.target) && (e.preventDefault(), e.stopImmediatePropagation(), n || c(e, !0));
	}
	function m() {
		if (clearTimeout(t), !i) return;
		let { detach: e, unlock: r } = i;
		i = void 0, e(), r && (n ? setTimeout(r, 10) : r());
	}
	return a;
}
// node_modules/vuetify/lib/components/VOverlay/useActivator.js
var PS = Q({
	target: [String, Object],
	activator: [String, Object],
	activatorProps: {
		type: Object,
		default: () => ({})
	},
	openOnClick: {
		type: Boolean,
		default: void 0
	},
	openOnHover: Boolean,
	openOnFocus: {
		type: Boolean,
		default: void 0
	},
	contextMenu: Boolean,
	closeOnContentClick: Boolean,
	...DS()
}, "VOverlay-activator");
function FS(e, { isActive: t, isTop: n, contentEl: r, isSubmenu: i = !1 }) {
	let a = Im("useActivator"), o = /* @__PURE__ */ N(), s = br(eS, null), c = !1, l = !1, u = !0, d = /* @__PURE__ */ N(!1), f = !1, p = () => !i || (s?.rootOpenedByHover?.() ?? d.value), m = X(() => e.openOnFocus || e.openOnFocus == null && e.openOnHover), h = X(() => e.openOnClick || e.openOnClick == null && !e.openOnHover && !m.value && !e.contextMenu), { runOpenDelay: g, runCloseDelay: _ } = OS(e, (r) => {
		r === (e.openOnHover && c || m.value && l) && !(e.openOnHover && t.value && !n.value) && (t.value !== r && (u = !0, r && (f = !0, d.value = c && e.openOnHover)), t.value = r);
	}), v = !1;
	z(t, (e) => {
		e ? (f || (d.value = !1), f = !1) : (v = !0, setTimeout(() => v = !1, 50), d.value = !1, f = !1);
	});
	let y = /* @__PURE__ */ N(), b;
	function x(e) {
		y.value = e;
		let t = o.value?.getBoundingClientRect();
		b = e && t && [e[0] - t.left, e[1] - t.top];
	}
	let S = NS({ handler: ({ originalEvent: e, clientX: t, clientY: n }) => {
		e.target.dispatchEvent(new MouseEvent("contextmenu", {
			bubbles: !0,
			cancelable: !0,
			clientX: t,
			clientY: n
		}));
	} }), C = {
		onClick: (e) => {
			(!v || t.value) && (e.stopPropagation(), o.value = e.currentTarget || e.target, t.value || x([e.clientX, e.clientY]), t.value = !t.value);
		},
		onMouseenter: (t) => {
			c = !0, o.value = t.currentTarget || t.target, e.target === "cursor" && x([t.clientX, t.clientY]), g();
		},
		onMousemove: (e) => {
			x([e.clientX, e.clientY]);
		},
		onMouseleave: (t) => {
			c = !1, e.target === "cursor" && (l = !1), p() && _();
		},
		onFocus: (e) => {
			v || vp(e.target, ":focus-visible") !== !1 && (l = !0, e.stopPropagation(), o.value = e.currentTarget || e.target, g());
		},
		onContextmenu: (e) => {
			e.preventDefault(), e.stopPropagation(), t.value ? t.value = !1 : (o.value = e.currentTarget || e.target, x(e.clientX || e.clientY ? [e.clientX, e.clientY] : void 0), t.value = !0);
		},
		onTouchstart: S.onTouchstart,
		onBlur: (e) => {
			let t = e.relatedTarget;
			t && !r.value?.contains(t) && (l = !1, e.stopPropagation(), _({ minDelay: 1 }));
		}
	}, w = X(() => {
		let t = {};
		return h.value && (t.onClick = C.onClick), e.openOnHover && (t.onMouseenter = C.onMouseenter, t.onMouseleave = C.onMouseleave, e.target === "cursor" && !h.value && (t.onMousemove = C.onMousemove)), e.contextMenu && (t.onContextmenu = C.onContextmenu, t.onTouchstart = C.onTouchstart), m.value && (t.onFocus = C.onFocus, t.onBlur = C.onBlur), t;
	}), T = X(() => {
		let n = {};
		if (e.openOnHover && (n.onMouseenter = () => {
			c = !0, g();
		}, n.onMouseleave = () => {
			c = !1, p() && _();
		}), m.value && (n.onFocusin = (e) => {
			e.target.matches(":focus-visible") && (l = !0, g());
		}, n.onFocusout = (e) => {
			let t = e.relatedTarget;
			t && !r.value?.contains(t) && (l = !1, _({ minDelay: 1 }));
		}), e.closeOnContentClick) {
			let e = br(eS, null);
			n.onClick = () => {
				t.value = !1, e?.closeParents();
			};
		}
		return n;
	}), E = X(() => {
		let t = {};
		return e.openOnHover && (t.onMouseenter = () => {
			u && (c = !0, u = !1, g());
		}, t.onMouseleave = () => {
			c = !1, p() && _();
		}), t;
	});
	z(n, (t) => {
		!t || !p() || (!e.openOnHover || c || m.value && l) && (!m.value || l || e.openOnHover && c) || r.value?.contains(pp()) || _();
	});
	function D() {
		let e = o.value?.getBoundingClientRect();
		b && e && (y.value = [e.left + b[0], e.top + b[1]]);
	}
	z(t, (t, n, r) => {
		t && e.contextMenu && !e.target && (document.addEventListener("scroll", D, {
			capture: !0,
			passive: !0
		}), r(() => document.removeEventListener("scroll", D, { capture: !0 })));
	}), wr(() => {
		o.value && e.contextMenu && kS(o.value);
	});
	function ee() {
		t.value || x(void 0);
	}
	let te = Sp();
	wr(() => {
		te.value && Zn(() => {
			o.value = te.el;
		});
	});
	let ne = Sp(), O = X(() => (e.target === "cursor" || e.contextMenu && !e.target) && y.value ? y.value : ne.value ? ne.el : LS(e.target, a) || o.value), re = X(() => Array.isArray(O.value) ? void 0 : O.value), k;
	return z(() => !!e.activator, (t) => {
		t && Cf ? (k = Ne(), k.run(() => {
			IS(e, a, {
				activatorEl: o,
				activatorEvents: w
			});
		})) : k && k.stop();
	}, {
		flush: "post",
		immediate: !0
	}), Fe(() => {
		S.cancel(), k?.stop();
	}), {
		activatorEl: o,
		activatorRef: te,
		target: O,
		targetEl: re,
		targetRef: ne,
		activatorEvents: w,
		contentEvents: T,
		scrimEvents: E,
		openedByHover: d,
		onAfterLeave: ee
	};
}
function IS(e, t, { activatorEl: n, activatorEvents: r }) {
	z(() => e.activator, (e, t) => {
		if (t && e !== t) {
			let e = o(t);
			e && a(e);
		}
		e && Zn(() => i());
	}, { immediate: !0 }), z(() => e.activatorProps, () => {
		i();
	}), Fe(() => {
		a();
	});
	function i(t = o(), n = e.activatorProps) {
		t && Hp(t, Y(r.value, n));
	}
	function a(t = o(), n = e.activatorProps) {
		t && Up(t, Y(r.value, n));
	}
	function o(r = e.activator) {
		let i = LS(r, t);
		return n.value = i?.nodeType === Node.ELEMENT_NODE ? i : void 0, n.value;
	}
}
function LS(e, t) {
	if (!e) return;
	let n;
	if (e === "parent") {
		let e = t?.proxy?.$el?.parentNode;
		for (; e?.hasAttribute("data-no-activator");) e = e.parentNode;
		n = e;
	} else n = /* @__PURE__ */ Bu(e) ? document.querySelector(e) : "$el" in e ? e.$el : e;
	return n;
}
// node_modules/vuetify/lib/composables/focusTrap.js
var RS = Q({
	retainFocus: Boolean,
	captureFocus: Boolean,
	disableInitialFocus: Boolean
}, "focusTrap"), zS = /* @__PURE__ */ new Map(), BS = 0;
function VS() {
	let e;
	for (let { isActive: t, contentEl: n } of zS.values()) t.value && n.value && (e = n.value);
	return e;
}
function HS(e) {
	let t = pp();
	if (e.key !== "Tab" || !t) return;
	let n = Array.from(zS.values()).filter(({ isActive: e, contentEl: n }) => e.value && n.value?.contains(t)).map((e) => e.contentEl.value), r, i = t;
	for (; i;) {
		if (n.includes(i)) {
			r = i;
			break;
		}
		i = i.parentElement;
	}
	if (!r) {
		let t = VS();
		if (!t) return;
		let n = fp(t).filter((e) => e.tabIndex >= 0);
		e.preventDefault(), n.length ? e.shiftKey ? n[n.length - 1].focus() : n[0].focus() : t.focus({ preventScroll: !0 });
		return;
	}
	let a = fp(r).filter((e) => e.tabIndex >= 0);
	if (!a.length) return;
	if (a.length === 1 && a[0].classList.contains("v-list") && a[0].contains(t)) {
		e.preventDefault();
		return;
	}
	let o = a[0], s = a[a.length - 1], c = t === o || t === r || o.classList.contains("v-list") && o.contains(t), l = t === s || s.classList.contains("v-list") && s.contains(t);
	e.shiftKey && c && (e.preventDefault(), s.focus()), !e.shiftKey && l && (e.preventDefault(), o.focus());
}
function US(e, { isActive: t, localTop: n, contentEl: r }) {
	let i = Symbol("trap"), a = !1, o = -1;
	async function s() {
		a = !0, o = window.setTimeout(() => {
			a = !1;
		}, 100);
	}
	async function c(e) {
		let i = e.relatedTarget, o = e.target;
		document.removeEventListener("pointerdown", s), document.removeEventListener("keydown", l), await new Promise((e) => requestAnimationFrame(e)), t.value && !a && i !== o && r.value && I(n) && ![document, r.value].includes(o) && !r.value.contains(o) && fp(r.value)[0]?.focus();
	}
	function l(e) {
		if (e.key === "Tab" && (document.removeEventListener("keydown", l), t.value && r.value && e.target && !r.value.contains(e.target))) {
			let t = fp(document.documentElement);
			if (e.shiftKey && e.target === t.at(0) || !e.shiftKey && e.target === t.at(-1)) {
				let t = fp(r.value);
				t.length > 0 && (e.preventDefault(), t[0].focus());
			}
		}
	}
	let u = /* @__PURE__ */ L(() => t.value && e.captureFocus && !e.disableInitialFocus);
	Cf && (z(() => e.retainFocus, (e) => {
		e ? zS.set(i, {
			isActive: t,
			contentEl: r
		}) : zS.delete(i);
	}, { immediate: !0 }), z(u, (e) => {
		e ? (document.addEventListener("pointerdown", s), document.addEventListener("focusin", c, { once: !0 }), document.addEventListener("keydown", l)) : (document.removeEventListener("pointerdown", s), document.removeEventListener("focusin", c), document.removeEventListener("keydown", l));
	}, { immediate: !0 }), BS++ < 1 && document.addEventListener("keydown", HS)), Fe(() => {
		zS.delete(i), Cf && (clearTimeout(o), document.removeEventListener("pointerdown", s), document.removeEventListener("focusin", c), document.removeEventListener("keydown", l), --BS < 1 && document.removeEventListener("keydown", HS));
	});
}
// node_modules/vuetify/lib/composables/hydration.js
function WS() {
	if (!Cf) return /* @__PURE__ */ P(!1);
	let { ssr: e } = Jg();
	if (e) {
		let e = /* @__PURE__ */ P(!1);
		return Qi(() => {
			e.value = !0;
		}), e;
	}
	return /* @__PURE__ */ P(!0);
}
// node_modules/vuetify/lib/composables/lazy.js
var GS = Q({ eager: Boolean }, "lazy");
function KS(e, t) {
	let n = /* @__PURE__ */ P(!1), r = /* @__PURE__ */ L(() => n.value || e.eager || t.value);
	z(t, () => n.value = !0);
	function i() {
		e.eager || (n.value = !1);
	}
	return {
		isBooted: n,
		hasContent: r,
		onAfterLeave: i
	};
}
// node_modules/vuetify/lib/composables/scopeId.js
function qS() {
	let e = Im("useScopeId").vnode.scopeId;
	return { scopeId: e ? { [e]: "" } : void 0 };
}
// node_modules/vuetify/lib/composables/stack.js
var JS = Symbol.for("vuetify:stack"), YS = /* @__PURE__ */ Zt([]);
function XS(e, t, n) {
	let r = Im("useStack"), i = !n, a = br(JS, void 0), o = /* @__PURE__ */ Zt({ activeChildren: /* @__PURE__ */ new Set() });
	yr(JS, o);
	let s = /* @__PURE__ */ P(Number(I(t)));
	Ch(e, () => {
		let e = YS.at(-1)?.[1];
		s.value = e ? e + 10 : Number(I(t)), i && YS.push([r.uid, s.value]), a?.activeChildren.add(r.uid), Fe(() => {
			if (i) {
				let e = (/* @__PURE__ */ sn(YS)).findIndex((e) => e[0] === r.uid);
				YS.splice(e, 1);
			}
			a?.activeChildren.delete(r.uid);
		});
	});
	let c = /* @__PURE__ */ P(!0);
	return i && wr(() => {
		let e = YS.at(-1)?.[0] === r.uid;
		setTimeout(() => c.value = e);
	}), {
		globalTop: /* @__PURE__ */ $t(c),
		localTop: /* @__PURE__ */ L(() => !o.activeChildren.size),
		stackStyles: /* @__PURE__ */ L(() => ({ zIndex: s.value }))
	};
}
// node_modules/vuetify/lib/composables/teleport.js
function ZS(e) {
	return { teleportTarget: X(() => {
		let t = e();
		if (t === !0 || !Cf) return;
		let n = t === !1 ? document.body : /* @__PURE__ */ Bu(t) ? document.querySelector(t) : t;
		if (!n) {
			oc(`Unable to locate target ${t}`);
			return;
		}
		let r = [...n.children].find((e) => e.matches(".v-overlay-container"));
		return r || (r = document.createElement("div"), r.className = "v-overlay-container", n.appendChild(r)), r;
	}) };
}
// node_modules/vuetify/lib/directives/click-outside/index.js
function QS() {
	return !0;
}
function $S(e, t, n, r = !1) {
	if (!e || !r && eC(e, n) === !1) return !1;
	let i = $m(t);
	if (typeof ShadowRoot < "u" && i instanceof ShadowRoot && i.host === e.target) return !1;
	let a = n.value, o = ((/* @__PURE__ */ zu(a) ? void 0 : a.include) || (() => []))();
	return o.push(t), !o.some((t) => t?.contains(e.target));
}
function eC(e, t) {
	let n = t.value;
	return ((/* @__PURE__ */ zu(n) ? void 0 : n.closeConditional) || QS)(e);
}
function tC(e, t, n, r = t._clickOutside.lastMousedownWasOutside) {
	let i = /* @__PURE__ */ zu(n.value) ? n.value : n.value.handler;
	e.shadowTarget = e.target, r && $S(e, t, n) && setTimeout(() => {
		eC(e, n) && i && i(e);
	}, 0);
}
function nC(e, t) {
	let n = $m(e);
	t(document), typeof ShadowRoot < "u" && n instanceof ShadowRoot && t(n);
}
var rC = {
	mounted(e, t) {
		let n = (n) => tC(n, e, t), r = (n) => tC(n, e, t, !0), i = (e) => e.button !== 2 && n(e), a = (n) => {
			e._clickOutside.lastMousedownWasOutside = $S(n, e, t, !0);
		};
		nC(e, (e) => {
			e.addEventListener("click", n, !0), e.addEventListener("auxclick", i, !0), e.addEventListener("contextmenu", r, !0), e.addEventListener("mousedown", a, !0);
		}), e._clickOutside ||= { lastMousedownWasOutside: !1 }, e._clickOutside[t.instance.$.uid] = {
			onClick: n,
			onAuxclick: i,
			onContextmenu: r,
			onMousedown: a
		};
	},
	beforeUnmount(e, t) {
		e._clickOutside && (nC(e, (n) => {
			if (!n || !e._clickOutside?.[t.instance.$.uid]) return;
			let { onClick: r, onAuxclick: i, onContextmenu: a, onMousedown: o } = e._clickOutside[t.instance.$.uid];
			n.removeEventListener("click", r, !0), n.removeEventListener("auxclick", i, !0), n.removeEventListener("contextmenu", a, !0), n.removeEventListener("mousedown", o, !0);
		}), delete e._clickOutside[t.instance.$.uid]);
	}
}, iC = /* @__PURE__ */ new WeakMap();
function aC(e) {
	let { modelValue: t, color: n, ...r } = e;
	return K(wc, {
		name: "fade-transition",
		appear: !0
	}, { default: () => [e.modelValue && G("div", Y({
		class: ["v-overlay__scrim", e.color.backgroundColorClasses.value],
		style: e.color.backgroundColorStyles.value
	}, r), null)] });
}
var oC = Q({
	absolute: Boolean,
	attach: [
		Boolean,
		String,
		Object
	],
	closeOnBack: {
		type: Boolean,
		default: !0
	},
	contained: Boolean,
	contentClass: null,
	contentProps: null,
	disabled: Boolean,
	opacity: [Number, String],
	noClickAnimation: Boolean,
	modelValue: Boolean,
	persistent: Boolean,
	scrim: {
		type: [Boolean, String],
		default: !0
	},
	zIndex: {
		type: [Number, String],
		default: 2e3
	},
	...PS(),
	...Fm(),
	...ev(),
	...GS(),
	...aS(),
	...bS(),
	...RS(),
	...a_(),
	...gv()
}, "VOverlay"), sC = $()({
	name: "VOverlay",
	directives: { vClickOutside: rC },
	inheritAttrs: !1,
	props: {
		_disableGlobalStack: Boolean,
		_submenu: Boolean,
		...Hf(oC(), ["disableInitialFocus"])
	},
	emits: {
		"click:outside": (e) => !0,
		"update:modelValue": (e) => !0,
		keydown: (e) => !0,
		afterEnter: () => !0,
		afterLeave: () => !0
	},
	setup(e, { slots: t, attrs: n, emit: r }) {
		let i = Im("VOverlay"), a = /* @__PURE__ */ N(), o = /* @__PURE__ */ N(), s = /* @__PURE__ */ N(), c = wh(e, "modelValue"), l = X({
			get: () => c.value,
			set: (t) => {
				t && e.disabled || (c.value = t);
			}
		}), { themeClasses: u } = __(e), { rtlClasses: d, isRtl: f } = Hh(), { hasContent: p, onAfterLeave: m } = KS(e, l), h = sv(() => /* @__PURE__ */ Bu(e.scrim) ? e.scrim : null), { globalTop: g, localTop: _, stackStyles: v } = XS(l, () => e.zIndex, e._disableGlobalStack), { activatorEl: y, activatorRef: b, target: x, targetEl: S, targetRef: C, activatorEvents: w, onAfterLeave: T, contentEvents: E, scrimEvents: D, openedByHover: ee } = FS(e, {
			isActive: l,
			isTop: _,
			contentEl: s,
			isSubmenu: e._submenu
		}), { teleportTarget: te } = ZS(() => {
			let t = e.attach || e.contained;
			if (t) return t;
			let n = y?.value?.getRootNode() || i.proxy?.$el?.getRootNode();
			return n instanceof ShadowRoot && n;
		}), { dimensionStyles: ne } = tv(e), O = WS(), re = X(() => e.locationStrategy === "static" ? sS(e.location) : void 0), { scopeId: k } = qS();
		z(() => e.disabled, (e) => {
			e && (l.value = !1);
		});
		let { contentStyles: ie, updateLocation: ae } = oS(e, {
			isRtl: f,
			contentEl: s,
			target: x,
			isActive: l
		});
		xS(e, {
			root: a,
			contentEl: s,
			targetEl: S,
			target: x,
			isActive: l,
			updateLocation: ae
		});
		let oe = br(eS, null);
		i.parent?.type?.name !== "VMenu" && yr(eS, null);
		function se(t) {
			r("click:outside", t), e.persistent ? he() : l.value = !1, e.scrim || oe?.closeParents(t);
		}
		function ce(t) {
			return l.value && _.value && (!e.scrim || t.target === o.value || t instanceof MouseEvent && t.shadowTarget === o.value);
		}
		US(e, {
			isActive: l,
			localTop: _,
			contentEl: s
		});
		let le = !1;
		wr(() => {
			s.value && (y.value ? iC.set(s.value, y.value) : iC.delete(s.value));
		});
		function ue(e) {
			let t = e, n = /* @__PURE__ */ new Set();
			for (; t;) {
				let e = t.closest(".v-overlay__content");
				if (!e || n.has(e)) return !1;
				if (e === s.value) return !0;
				n.add(e), t = iC.get(e) ?? null;
			}
			return !1;
		}
		function de() {
			let e = y.value;
			if (!e || !e.isConnected || e.closest(".v-overlay__content") || s.value?._clickOutside?.lastMousedownWasOutside) return;
			let t = pp();
			if (!((!t || t === document.body) && le || t === e || e.contains(t) || ue(t))) return;
			let n = e.parentElement, r = n ? fp(n) : [], i;
			if (r.includes(e)) i = e;
			else {
				let t = fp(e);
				i = t.find((e) => e.tagName === "INPUT" || e.tagName === "TEXTAREA") ?? t[0];
			}
			i?.focus({ preventScroll: !0 });
		}
		z(l, (e) => {
			if (e) {
				let e = pp(), t = y.value;
				le = !!t && (e === t || t.contains(e)), s.value && (s.value.inert = !1), s.value?._clickOutside && (s.value._clickOutside.lastMousedownWasOutside = !1);
			} else s.value && (s.value.inert = !0), de();
		}, { flush: "post" }), Cf && z(l, (e) => {
			e ? window.addEventListener("keydown", fe) : window.removeEventListener("keydown", fe);
		}, { immediate: !0 }), ta(() => {
			Cf && window.removeEventListener("keydown", fe);
		});
		function fe(t) {
			t.key === "Escape" && g.value && (s.value?.contains(pp()) || r("keydown", t), e.persistent ? he() : (l.value = !1, s.value?.contains(pp()) && y.value?.focus()));
		}
		function pe(e) {
			(e.key !== "Escape" || g.value) && r("keydown", e);
		}
		let A = jy();
		Ch(() => e.closeOnBack, () => {
			Fy(A, () => {
				if (g.value && l.value) return e.persistent ? he() : l.value = !1, !1;
			});
		});
		let me = /* @__PURE__ */ N();
		z(() => l.value && (e.absolute || e.contained) && te.value == null, (e) => {
			if (e) {
				let e = ah(a.value);
				e && e !== document.scrollingElement && (me.value = e.scrollTop);
			}
		});
		function he() {
			e.noClickAnimation || s.value && Bp(s.value, [
				{ transformOrigin: "center" },
				{ transform: "scale(1.03)" },
				{ transformOrigin: "center" }
			], {
				duration: 150,
				easing: "cubic-bezier(0.4, 0, 0.2, 1)"
			});
		}
		function ge() {
			r("afterEnter");
		}
		function _e() {
			m(), T(), r("afterLeave");
		}
		return uh(() => G(V, null, [t.activator?.({
			isActive: l.value,
			targetRef: C,
			props: Y({ ref: b }, w.value, e.activatorProps)
		}), O.value && p.value && K(Vr, {
			disabled: !te.value,
			to: te.value
		}, { default: () => [G("div", Y({
			class: [
				"v-overlay",
				{
					"v-overlay--absolute": e.absolute || e.contained,
					"v-overlay--active": l.value,
					"v-overlay--contained": e.contained
				},
				re.value,
				u.value,
				d.value,
				e.class
			],
			style: [
				v.value,
				{
					"--v-overlay-opacity": e.opacity,
					top: Z(me.value)
				},
				e.style
			],
			ref: a,
			onKeydown: pe
		}, k, n), [K(aC, Y({
			color: h,
			modelValue: l.value && !!e.scrim,
			ref: o
		}, D.value), null), K(_v, {
			appear: !0,
			persisted: !0,
			transition: e.transition,
			target: x.value,
			onAfterEnter: ge,
			onAfterLeave: _e
		}, { default: () => [_r(G("div", Y({
			ref: s,
			class: ["v-overlay__content", e.contentClass],
			style: [ne.value, ie.value]
		}, E.value, e.contentProps), [t.default?.({ isActive: l })]), [[Hc, l.value], [rC, {
			handler: se,
			closeConditional: ce,
			include: () => l.value ? [e.contextMenu && !e.openOnClick ? void 0 : y.value, ...Array.from(document.querySelectorAll(".v-overlay__content")).filter(ue)] : []
		}]])] })])] })])), {
			activatorEl: y,
			scrimEl: o,
			target: x,
			animateClick: he,
			contentEl: s,
			rootEl: a,
			globalTop: g,
			localTop: _,
			updateLocation: ae,
			openedByHover: ee
		};
	}
}), cC = Q({
	_disableKeys: Boolean,
	id: String,
	submenu: Boolean,
	openOnArrow: {
		type: Boolean,
		default: !0
	},
	...Hf(oC({
		captureFocus: !0,
		closeDelay: 250,
		closeOnContentClick: !0,
		locationStrategy: "connected",
		location: void 0,
		openDelay: 300,
		scrim: !1,
		scrollStrategy: "reposition",
		transition: { component: W_ }
	}), ["absolute"])
}, "VMenu"), lC = $()({
	name: "VMenu",
	props: cC(),
	emits: {
		"update:modelValue": (e) => !0,
		"click:outside": (e) => !0,
		afterEnter: () => !0,
		afterLeave: () => !0
	},
	setup(e, { emit: t, slots: n }) {
		let r = wh(e, "modelValue"), { scopeId: i } = qS(), { isRtl: a } = Hh(), o = oi(), s = /* @__PURE__ */ L(() => e.id || `v-menu-${o}`), c = /* @__PURE__ */ N(), l = br(eS, null), u = /* @__PURE__ */ P(/* @__PURE__ */ new Map());
		yr(eS, {
			register(e, t) {
				for (let [t, n] of [...u.value]) t !== e && n();
				u.value.set(e, t);
			},
			unregister(e) {
				u.value.delete(e);
			},
			closeParents(t) {
				let n = !t || c.value?.contentEl?._clickOutside?.lastMousedownWasOutside;
				setTimeout(() => {
					!u.value.size && !e.persistent && n && (r.value = !1, l?.closeParents(t));
				}, 40);
			},
			rootOpenedByHover: e.submenu && l ? l.rootOpenedByHover : () => c.value?.openedByHover ?? !1
		}), ta(() => l?.unregister(o)), Wi(() => r.value = !1), z(r, (e) => {
			if (e) l?.register(o, () => {
				r.value = !1;
			});
			else {
				l?.unregister(o);
				for (let [, e] of [...u.value]) e();
			}
		}, { immediate: !0 }), z(r, (t) => {
			t && e.contextMenu && d();
		}, { flush: "post" });
		function d(e = 1) {
			let t = c.value?.contentEl;
			t && r.value && !t.contains(pp()) && (t.focus({ preventScroll: !0 }), !t.contains(pp()) && e <= 10 && requestAnimationFrame(() => d(e + 1)));
		}
		function f(t) {
			if (!e.disabled) {
				if (t.key === "Tab") {
					if (e.submenu && !e.retainFocus) {
						t.preventDefault(), r.value = !1, c.value?.activatorEl?.focus();
						return;
					}
					!mp(fp(c.value?.contentEl, !1), t.shiftKey ? "prev" : "next", (e) => e.tabIndex >= 0) && !e.retainFocus && (r.value = !1);
				} else e.submenu && t.key === (a.value ? "ArrowRight" : "ArrowLeft") ? (r.value = !1, c.value?.activatorEl?.focus()) : t.target === c.value?.contentEl && ["ArrowUp", "ArrowDown"].includes(t.key) && (t.preventDefault(), p(t));
			}
		}
		function p(e) {
			let t = c.value?.contentEl;
			if (!t || !r.value || !["ArrowUp", "ArrowDown"].includes(e.key)) return;
			let n = fp(t), i = (e.key === "ArrowUp" ? n.at(-1) : n[0])?.getAttribute("role") ?? "", a = ["option", "listbox"].includes(i) && n.find((e) => e.getAttribute("role") === "option" && e.getAttribute("aria-selected") === "true" && e.offsetParent != null);
			a ? a.focus() : hp(t, e.key === "ArrowDown" ? "next" : "prev");
		}
		function m(t) {
			if (e.disabled || e._disableKeys || t.isComposing) return;
			let n = c.value?.contentEl;
			if (n && r.value) {
				if (t.key === "ArrowDown" || t.key === "ArrowUp") {
					if (!e.openOnArrow) return;
					t.preventDefault(), t.stopImmediatePropagation(), hp(n, t.key === "ArrowDown" ? "next" : "prev");
				} else e.submenu && (t.key === (a.value ? "ArrowRight" : "ArrowLeft") ? (r.value = !1, c.value?.activatorEl?.focus()) : t.key === (a.value ? "ArrowLeft" : "ArrowRight") && (t.preventDefault(), hp(n, "first")));
			} else (e.submenu ? t.key === (a.value ? "ArrowLeft" : "ArrowRight") : e.openOnArrow && !e.contextMenu && ["ArrowDown", "ArrowUp"].includes(t.key)) && (r.value = !0, t.preventDefault(), h(t));
		}
		function h(e, t = 1) {
			if (!r.value) return;
			let n = c.value?.contentEl;
			n?.contains(pp()) || n && fp(n).length && (["ArrowUp", "ArrowDown"].includes(e.key) ? p(e) : m(e), n.contains(pp())) || t <= 10 && requestAnimationFrame(() => h(e, t + 1));
		}
		let g = X(() => Y({
			"aria-haspopup": "menu",
			"aria-expanded": String(r.value),
			"aria-controls": s.value,
			"aria-owns": s.value,
			onKeydown: m
		}, e.activatorProps));
		return uh(() => {
			let a = sC.filterProps(e);
			return K(sC, Y({
				ref: c,
				id: s.value,
				class: ["v-menu", e.class],
				style: e.style
			}, a, {
				modelValue: r.value,
				"onUpdate:modelValue": (e) => r.value = e,
				absolute: !0,
				_submenu: e.submenu,
				activatorProps: g.value,
				contentProps: e.contextMenu ? Y({ tabindex: -1 }, e.contentProps) : e.contentProps,
				location: e.location ?? (e.submenu ? "end" : "bottom"),
				onKeydown: f,
				"onClick:outside": (e) => t("click:outside", e),
				onAfterEnter: () => t("afterEnter"),
				onAfterLeave: () => t("afterLeave")
			}, i), {
				activator: n.activator,
				default: (...e) => K($_, { root: "VMenu" }, { default: () => [n.default?.(...e)] })
			});
		}), Ab({
			id: s,
			ΨopenChildren: u
		}, c);
	}
}), uC = Q({
	color: String,
	...Cv(),
	...Fm(),
	...ev(),
	...Tv(),
	...Ov(),
	...Oy(),
	...mv(),
	...F_(),
	...a_()
}, "VSheet"), dC = $()({
	name: "VSheet",
	props: uC(),
	setup(e, { slots: t }) {
		let { themeClasses: n } = __(e), { backgroundColorClasses: r, backgroundColorStyles: i } = sv(() => e.color), { borderClasses: a } = wv(e), { dimensionStyles: o } = tv(e), { elevationClasses: s } = Ev(e), { locationStyles: c } = kv(e), { positionClasses: l } = ky(e), { roundedClasses: u, roundedStyles: d } = hv(e);
		return uh(() => K(e.tag, {
			class: j([
				"v-sheet",
				n.value,
				r.value,
				a.value,
				s.value,
				l.value,
				u.value,
				e.class
			]),
			style: A([
				i.value,
				o.value,
				c.value,
				d.value,
				e.style
			])
		}, t)), {};
	}
}), fC = Q({
	active: Boolean,
	disabled: Boolean,
	max: [Number, String],
	value: {
		type: [Number, String],
		default: 0
	},
	...Fm(),
	...gv({ transition: { component: Y_ } })
}, "VCounter"), pC = $()({
	name: "VCounter",
	functional: !0,
	props: fC(),
	setup(e, { slots: t }) {
		let n = /* @__PURE__ */ P(e.max);
		z(() => e.max, (e) => e != null && (n.value = e));
		let r = /* @__PURE__ */ L(() => e.active ? e.max : n.value), i = /* @__PURE__ */ L(() => r.value ? `${e.value} / ${r.value}` : String(e.value));
		return uh(() => K(_v, {
			transition: e.transition,
			appear: !0
		}, { default: () => [_r(G("div", {
			class: j([
				"v-counter",
				{ "text-error": r.value && !e.disabled && parseFloat(e.value) > parseFloat(r.value) },
				e.class
			]),
			style: A(e.style)
		}, [t.default ? t.default({
			counter: i.value,
			max: r.value,
			value: e.value
		}) : i.value]), [[Hc, e.active]])] })), {};
	}
}), mC = Q({
	floating: Boolean,
	...Fm()
}, "VFieldLabel"), hC = $()({
	name: "VFieldLabel",
	props: mC(),
	setup(e, { slots: t }) {
		return uh(() => K(xb, {
			class: j([
				"v-field-label",
				{ "v-field-label--floating": e.floating },
				e.class
			]),
			style: A(e.style)
		}, t)), {};
	}
}), gC = [
	"underlined",
	"outlined",
	"filled",
	"solo",
	"solo-inverted",
	"solo-filled",
	"plain"
], _C = Q({
	appendInnerIcon: fh,
	bgColor: String,
	clearable: Boolean,
	clearIcon: {
		type: fh,
		default: "$clear"
	},
	active: Boolean,
	centerAffix: {
		type: Boolean,
		default: void 0
	},
	color: String,
	baseColor: String,
	dirty: Boolean,
	disabled: {
		type: Boolean,
		default: null
	},
	glow: Boolean,
	error: Boolean,
	flat: Boolean,
	iconColor: [Boolean, String],
	label: String,
	persistentClear: Boolean,
	prependInnerIcon: fh,
	reverse: Boolean,
	singleLine: Boolean,
	variant: {
		type: String,
		default: "filled",
		validator: (e) => gC.includes(e)
	},
	"onClick:clear": lp(),
	"onClick:appendInner": lp(),
	"onClick:prependInner": lp(),
	...Fm(),
	...wy(),
	...mv(),
	...a_()
}, "VField"), vC = $()({
	name: "VField",
	inheritAttrs: !1,
	props: {
		id: String,
		details: Boolean,
		labelId: String,
		...Ib(),
		..._C()
	},
	emits: {
		"update:focused": (e) => !0,
		"update:modelValue": (e) => !0
	},
	setup(e, { attrs: t, emit: n, slots: r }) {
		let { themeClasses: i } = __(e), { loaderClasses: a } = Ty(e), { focusClasses: o, isFocused: s, focus: c, blur: l } = Lb(e), { InputIcon: u } = Nb(e), { roundedClasses: d, roundedStyles: f } = hv(e), { rtlClasses: p } = Hh(), m = /* @__PURE__ */ L(() => e.dirty || e.active), h = /* @__PURE__ */ L(() => !!(e.label || r.label)), g = /* @__PURE__ */ L(() => !e.singleLine && h.value), _ = oi(), v = X(() => e.id || `input-${_}`), y = /* @__PURE__ */ L(() => e.details ? `${v.value}-messages` : void 0), b = /* @__PURE__ */ N(), x = /* @__PURE__ */ N(), S = /* @__PURE__ */ N(), C = X(() => ["plain", "underlined"].includes(e.variant)), w = X(() => e.error || e.disabled ? void 0 : m.value && s.value ? e.color : e.baseColor), T = X(() => {
			if (e.iconColor === !0 || !e.iconColor && e.glow && s.value) return w.value;
			if (!(!e.iconColor || e.glow && !s.value)) return e.iconColor;
		}), { backgroundColorClasses: E, backgroundColorStyles: D } = sv(() => e.bgColor), { textColorClasses: ee, textColorStyles: te } = ov(w);
		z(m, (e) => {
			if (g.value && !Df()) {
				let t = b.value.$el, n = x.value.$el;
				requestAnimationFrame(() => {
					let r = zp(t), i = new Fp(n), a = i.x - r.x, o = i.y - r.y - (r.height / 2 - i.height / 2), s = i.width / .75, c = Math.abs(s - r.width) > 1 ? { maxWidth: Z(s) } : void 0, l = getComputedStyle(t), u = getComputedStyle(n), d = parseFloat(l.transitionDuration) * 1e3 || 150, f = parseFloat(u.getPropertyValue("--v-field-label-scale")), p = u.getPropertyValue("color");
					t.style.visibility = "visible", n.style.visibility = "hidden", Bp(t, {
						transform: `translate(${a}px, ${o}px) scale(${f})`,
						color: p,
						...c
					}, {
						duration: d,
						easing: eh,
						direction: e ? "normal" : "reverse"
					}).finished.then(() => {
						t.style.removeProperty("visibility"), n.style.removeProperty("visibility");
					});
				});
			}
		}, { flush: "post" });
		let ne = X(() => ({
			isActive: m,
			isFocused: s,
			controlRef: S,
			iconColor: T,
			blur: l,
			focus: c
		})), O = /* @__PURE__ */ L(() => {
			let e = !m.value;
			return {
				"aria-hidden": e,
				for: e ? void 0 : v.value
			};
		}), re = /* @__PURE__ */ L(() => {
			let e = g.value && m.value;
			return {
				"aria-hidden": e,
				for: e ? void 0 : v.value
			};
		});
		function k(e) {
			e.target !== pp() && e.preventDefault();
		}
		return uh(() => {
			let n = e.variant === "outlined", s = !!(r["prepend-inner"] || e.prependInnerIcon), _ = !!(e.clearable || r.clear) && !e.disabled, S = !!(r["append-inner"] || e.appendInnerIcon || _), w = () => r.label ? r.label({
				...ne.value,
				label: e.label,
				props: { for: v.value }
			}) : e.label;
			return G("div", Y({
				class: [
					"v-field",
					{
						"v-field--active": m.value,
						"v-field--appended": S,
						"v-field--center-affix": e.centerAffix ?? !C.value,
						"v-field--disabled": e.disabled,
						"v-field--dirty": e.dirty,
						"v-field--error": e.error,
						"v-field--glow": e.glow,
						"v-field--flat": e.flat,
						"v-field--has-background": !!e.bgColor,
						"v-field--persistent-clear": e.persistentClear,
						"v-field--prepended": s,
						"v-field--reverse": e.reverse,
						"v-field--single-line": e.singleLine,
						"v-field--no-label": !w(),
						[`v-field--variant-${e.variant}`]: !0
					},
					i.value,
					E.value,
					o.value,
					a.value,
					d.value,
					p.value,
					e.class
				],
				style: [
					D.value,
					f.value,
					e.style
				],
				onClick: k
			}, t), [
				G("div", { class: "v-field__overlay" }, null),
				K(Ey, {
					name: "v-field",
					active: !!e.loading,
					color: e.error ? "error" : /* @__PURE__ */ Bu(e.loading) ? e.loading : e.color
				}, { default: r.loader }),
				s && G("div", {
					key: "prepend",
					class: "v-field__prepend-inner"
				}, [r["prepend-inner"] ? r["prepend-inner"](ne.value) : e.prependInnerIcon && K(u, {
					key: "prepend-icon",
					name: "prependInner",
					color: T.value
				}, null)]),
				G("div", {
					class: "v-field__field",
					"data-no-activator": ""
				}, [
					[
						"filled",
						"solo",
						"solo-inverted",
						"solo-filled"
					].includes(e.variant) && g.value && K(hC, Y({
						key: "floating-label",
						ref: x,
						class: [ee.value],
						floating: !0
					}, O.value, { style: te.value }), { default: () => [w()] }),
					h.value && K(hC, Y({
						key: "label",
						ref: b,
						id: e.labelId
					}, re.value), { default: () => [w()] }),
					r.default?.({
						...ne.value,
						props: {
							id: v.value,
							class: "v-field__input",
							"aria-describedby": y.value
						},
						focus: c,
						blur: l
					}) ?? G("div", {
						id: v.value,
						class: "v-field__input",
						"aria-describedby": y.value
					}, null)
				]),
				_ && K(Z_, { key: "clear" }, { default: () => [_r(G("div", {
					class: "v-field__clearable",
					onMousedown: (e) => {
						e.preventDefault(), e.stopPropagation();
					}
				}, [K($_, { defaults: { VIcon: { icon: e.clearIcon } } }, { default: () => [r.clear ? r.clear({
					...ne.value,
					props: {
						onFocus: c,
						onBlur: l,
						onClick: e["onClick:clear"],
						tabindex: -1
					}
				}) : K(u, {
					name: "clear",
					onFocus: c,
					onBlur: l,
					tabindex: -1
				}, null)] })]), [[Hc, e.dirty]])] }),
				S && G("div", {
					key: "append",
					class: "v-field__append-inner"
				}, [r["append-inner"] ? r["append-inner"](ne.value) : e.appendInnerIcon && K(u, {
					key: "append-icon",
					name: "appendInner",
					color: T.value
				}, null)]),
				G("div", {
					class: j(["v-field__outline", ee.value]),
					style: A(te.value)
				}, [n && G(V, null, [
					G("div", { class: "v-field__outline__start" }, null),
					g.value && G("div", { class: "v-field__outline__notch" }, [K(hC, Y({
						ref: x,
						floating: !0
					}, O.value), { default: () => [w()] })]),
					G("div", { class: "v-field__outline__end" }, null)
				]), C.value && g.value && K(hC, Y({
					ref: x,
					floating: !0
				}, O.value), { default: () => [w()] })])
			]);
		}), {
			controlRef: S,
			fieldIconColor: T
		};
	}
}), yC = Q({ autocomplete: String }, "autocomplete");
function bC(e) {
	let t = oi(), n = /* @__PURE__ */ P(0), r = /* @__PURE__ */ L(() => e.autocomplete === "suppress");
	return {
		isSuppressing: r,
		fieldAutocomplete: /* @__PURE__ */ L(() => r.value ? "off" : e.autocomplete),
		fieldName: /* @__PURE__ */ L(() => {
			if (e.name) return r.value ? `${e.name}-${t}-${n.value}` : e.name;
		}),
		update: () => n.value = (/* @__PURE__ */ new Date()).getTime()
	};
}
// node_modules/vuetify/lib/composables/autofocus.js
function xC(e) {
	function t(t, n) {
		if (!e.autofocus || !t) return;
		let r = n[0].target, i = r.matches("input,textarea") ? r : r.querySelector("input,textarea");
		setTimeout(() => i?.focus(), 50);
	}
	return { onIntersect: t };
}
// node_modules/vuetify/lib/components/VTextField/VTextField.js
var SC = [
	"color",
	"file",
	"time",
	"date",
	"datetime-local",
	"week",
	"month"
], CC = Q({
	autofocus: Boolean,
	counter: {
		type: [
			Boolean,
			Number,
			String
		],
		default: void 0
	},
	counterValue: [Number, Function],
	prefix: String,
	placeholder: String,
	persistentPlaceholder: Boolean,
	persistentCounter: Boolean,
	suffix: String,
	role: String,
	type: {
		type: String,
		default: "text"
	},
	modelModifiers: Object,
	...yC(),
	...Hf(Hb(), ["direction"]),
	..._C()
}, "VTextField"), wC = $()({
	name: "VTextField",
	directives: { vIntersect: bv },
	inheritAttrs: !1,
	props: CC(),
	emits: {
		"click:control": (e) => !0,
		"mousedown:control": (e) => !0,
		"update:focused": (e) => !0,
		"update:modelValue": (e) => !0
	},
	setup(e, { attrs: t, emit: n, slots: r }) {
		let i = wh(e, "modelValue", void 0, (e) => Object.is(e, -0) ? "-0" : e), { isFocused: a, focus: o, blur: s } = Lb(e), { onIntersect: c } = xC(e), l = X(() => /* @__PURE__ */ zu(e.counterValue) ? e.counterValue(i.value) : /* @__PURE__ */ Vu(e.counterValue) ? e.counterValue : (i.value ?? "").toString().length), u = X(() => {
			if (t.maxlength) return t.maxlength;
			if (e.counter && (/* @__PURE__ */ Vu(e.counter) || /* @__PURE__ */ Bu(e.counter))) return e.counter;
		}), d = X(() => ["plain", "underlined"].includes(e.variant)), f = /* @__PURE__ */ N(), p = /* @__PURE__ */ N(), m = /* @__PURE__ */ N();
		z(() => e.type, () => void m.value?.offsetHeight, { flush: "post" });
		let h = bC(e), g = X(() => SC.includes(e.type) || e.persistentPlaceholder || a.value || e.active);
		function _() {
			h.isSuppressing.value && h.update(), a.value || o(), Zn(() => {
				m.value !== pp() && m.value?.focus();
			});
		}
		function v(e) {
			n("mousedown:control", e), e.target !== m.value && (_(), e.preventDefault());
		}
		function y(e) {
			n("click:control", e);
		}
		function b(t, n) {
			t.stopPropagation(), _(), Zn(() => {
				n(), dp(e["onClick:clear"], t);
			});
		}
		function x(t) {
			let n = t.target;
			if (!(e.modelModifiers?.trim && [
				"text",
				"search",
				"password",
				"tel",
				"url"
			].includes(e.type))) {
				i.value = n.value;
				return;
			}
			let r = n.value, a = n.selectionStart, o = n.selectionEnd;
			i.value = r, Zn(() => {
				let e = 0;
				r.trimStart().length === n.value.length && (e = r.length - n.value.length), a != null && (n.selectionStart = a - e), o != null && (n.selectionEnd = o - e);
			});
		}
		return uh(() => {
			let n = !!(r.counter || e.counter !== void 0), _ = e.counter !== !1 && e.counter !== null && (e.persistentCounter || a.value), S = e.hideDetails !== !0 && !!(r.details || n), C = !!(r.details || n && _), [w, T] = Kf(t), { modelValue: E, ...D } = Ub.filterProps(e), ee = vC.filterProps(e);
			return K(Ub, Y({
				ref: f,
				modelValue: i.value,
				"onUpdate:modelValue": (e) => i.value = e,
				class: [
					"v-text-field",
					{
						"v-text-field--prefixed": e.prefix,
						"v-text-field--suffixed": e.suffix,
						"v-input--plain-underlined": d.value
					},
					e.class
				],
				style: e.style
			}, w, D, {
				centerAffix: !d.value,
				focused: a.value,
				detailsActive: C,
				indentDetails: e.indentDetails ?? !d.value
			}), {
				...r,
				default: ({ id: t, isDisabled: n, isDirty: l, isReadonly: u, isValid: d, hasDetails: f, reset: _ }) => K(vC, Y({
					ref: p,
					onMousedown: v,
					onClick: y,
					"onClick:clear": (e) => b(e, _),
					role: e.role
				}, Hf(ee, ["onClick:clear"]), {
					id: t.value,
					labelId: `${t.value}-label`,
					active: g.value || l.value,
					dirty: l.value || e.dirty,
					disabled: n.value,
					focused: a.value,
					details: f.value,
					error: d.value === !1
				}), {
					...r,
					default: ({ props: { class: a, ...l }, controlRef: d }) => {
						let f = G("input", Y({
							ref: (e) => m.value = d.value = e,
							value: i.value,
							onInput: x,
							autofocus: e.autofocus,
							readonly: u.value,
							disabled: n.value,
							name: h.fieldName.value,
							autocomplete: h.fieldAutocomplete.value,
							placeholder: e.placeholder,
							size: 1,
							role: e.role,
							type: e.type,
							onFocus: o,
							onBlur: s,
							"aria-labelledby": `${t.value}-label`
						}, l, T), null);
						return G(V, null, [
							e.prefix && G("span", { class: "v-text-field__prefix" }, [G("span", { class: "v-text-field__prefix__text" }, [e.prefix])]),
							_r(r.default ? G("div", {
								class: j(a),
								"data-no-activator": ""
							}, [r.default({ id: t }), f]) : ws(f, { class: a }), [[
								bv,
								c,
								null,
								{ once: !0 }
							]]),
							e.suffix && G("span", { class: "v-text-field__suffix" }, [G("span", { class: "v-text-field__suffix__text" }, [e.suffix])])
						]);
					}
				}),
				details: S ? (t) => G(V, null, [r.details?.(t), n && G(V, null, [G("span", null, null), K(pC, {
					active: _,
					value: l.value,
					max: u.value,
					disabled: e.disabled
				}, r.counter)])]) : void 0
			});
		}), Ab({}, f, p, m);
	}
}), TC = Q({
	renderless: Boolean,
	...Fm()
}, "VVirtualScrollItem"), EC = $()({
	name: "VVirtualScrollItem",
	inheritAttrs: !1,
	props: TC(),
	emits: { "update:height": (e) => !0 },
	setup(e, { attrs: t, emit: n, slots: r }) {
		let i = Sp(), a = /* @__PURE__ */ P();
		cf(() => i.el, (e) => {
			a.value = e[0].borderBoxSize?.[0]?.blockSize ?? e[0].target.offsetHeight;
		}, { box: "border-box" }), z(a, (e) => {
			e != null && n("update:height", e);
		}), uh(() => e.renderless ? G(V, null, [r.default?.({ itemRef: i })]) : G("div", Y({
			ref: i,
			class: ["v-virtual-scroll__item", e.class],
			style: e.style
		}, t), [r.default?.()]));
	}
}), DC = -1, OC = 1, kC = 100, AC = Q({
	itemHeight: {
		type: [Number, String],
		default: null
	},
	itemKey: {
		type: [
			String,
			Array,
			Function
		],
		default: null
	},
	height: [Number, String]
}, "virtual");
function jC(e, t) {
	let n = Jg(), r = /* @__PURE__ */ P(0);
	wr(() => {
		r.value = parseFloat(e.itemHeight || 0);
	});
	let i = /* @__PURE__ */ P(0), a = /* @__PURE__ */ P(Math.ceil((parseInt(e.height) || n.height.value) / (r.value || 16)) || 1), o = /* @__PURE__ */ P(0), s = /* @__PURE__ */ P(0), c = /* @__PURE__ */ N(), l = /* @__PURE__ */ N(), u = 0, { height: d } = lf(c), f = X(() => c.value === document.documentElement ? n.height.value : d.value || parseInt(e.height) || 0), p = X(() => !!(c.value && l.value && f.value && r.value)), m = Array.from({ length: t.value.length }), h = Array.from({ length: t.value.length }), g = /* @__PURE__ */ new Map(), _ = /* @__PURE__ */ P(0), v = -1, y = "start", b = 0;
	function x(e) {
		return m[e] || r.value;
	}
	let S = Jf(() => {
		let e = performance.now();
		h[0] = 0;
		let n = t.value.length;
		for (let e = 1; e <= n; e++) h[e] = (h[e - 1] || 0) + x(e - 1);
		_.value = Math.max(_.value, performance.now() - e), ae();
	}, _), C = z(p, (e) => {
		e && (C(), u = l.value.offsetTop, S.immediate(), ae(), ~v && Zn(() => {
			Cf && window.requestAnimationFrame(() => {
				~v && ce(v, y);
			});
		}));
	});
	Fe(() => {
		S.clear();
	});
	function w() {
		let e = 0;
		for (let t of g.values()) e += t;
		let t = 0;
		for (let n of [...g.keys()].sort((e, t) => e - t)) if (t += g.get(n), t * 2 >= e) return n;
		return r.value;
	}
	function T(e, t) {
		let n = m[e], i = r.value;
		if (t > 0) {
			if (n) {
				let e = g.get(n) - 1;
				e ? g.set(n, e) : g.delete(n);
			}
			g.set(t, (g.get(t) ?? 0) + 1), r.value = w();
		}
		(n !== t || i !== r.value) && (m[e] = t, S());
	}
	function E(e) {
		e = Yf(e, 0, t.value.length);
		let n = Math.floor(e), r = e % 1, i = n + 1, a = h[n] || 0;
		return a + ((h[i] || a) - a) * r;
	}
	function D(e) {
		return MC(h, e);
	}
	let ee = 0, te = 0, ne = 0;
	z(f, (e, t) => {
		ae(), e < t && requestAnimationFrame(() => {
			te = 0, ae();
		});
	});
	let O = -1;
	function re() {
		if (!c.value || !l.value) return;
		let e = c.value.scrollTop, t = performance.now();
		t - ne > 500 ? (te = Math.sign(e - ee), u = l.value.offsetTop) : te = e - ee, ee = e, ne = t, window.clearTimeout(O), O = window.setTimeout(k, 500), ae();
	}
	function k() {
		c.value && l.value && (te = 0, ne = 0, window.clearTimeout(O), ae());
	}
	let ie = -1;
	function ae() {
		cancelAnimationFrame(ie), ie = requestAnimationFrame(oe);
	}
	function oe() {
		if (!c.value || !f.value || !r.value) return;
		let e = ee - u, n = Math.sign(te), l = Yf(D(Math.max(0, e - kC)), 0, t.value.length), d = Yf(D(e + f.value + kC) + 1, l + 1, t.value.length);
		if ((n !== DC || l < i.value) && (n !== OC || d > a.value)) {
			let e = E(i.value) - E(l), n = E(d) - E(a.value);
			Math.max(e, n) > kC ? (i.value = l, a.value = d) : (l <= 0 && (i.value = l), d >= t.value.length && (a.value = d, i.value = l));
		}
		o.value = E(i.value), s.value = E(t.value.length) - E(a.value);
	}
	function se(e, t) {
		let n = E(e);
		if (t === "center") return Math.max(0, n - f.value / 2 + x(e) / 2);
		if (t === "end") {
			let t = c.value?.clientHeight || f.value;
			return Math.max(0, n + u - t + x(e));
		}
		return n;
	}
	function ce(e, n = "start") {
		v !== e && (b = 0);
		let l = E(e);
		if (!c.value || e && !l) {
			v = e, y = n;
			return;
		}
		let u = r.value || 16, d = Math.ceil(kC / u), p = Math.max(1, Math.ceil((f.value || 0) / u)), m = n === "center" ? Math.ceil(p / 2) : n === "end" ? p : 0;
		i.value = Yf(e - m - d, 0, Math.max(0, t.value.length - 1)), a.value = Yf(e - m + p + d, i.value + 1, t.value.length), o.value = E(i.value), s.value = E(t.value.length) - E(a.value), te = 0, ne = 0, v = e, y = n, Zn(() => {
			let t = c.value;
			if (!t || !~v || v !== e) return;
			let r = se(e, n);
			t.scrollTop = r, ee = t.scrollTop, e && t.scrollTop < r - 1 && t.scrollHeight > b ? (b = t.scrollHeight, Cf && requestAnimationFrame(() => {
				v === e && ce(e, n);
			})) : (v = -1, y = "start", ae());
		});
	}
	let le = X(() => t.value.slice(i.value, a.value).map((t, n) => {
		let r = n + i.value;
		return {
			raw: t,
			index: r,
			key: Mf(t, e.itemKey, r)
		};
	}));
	return z(t, () => {
		m = Array.from({ length: t.value.length }), h = Array.from({ length: t.value.length }), g = /* @__PURE__ */ new Map(), S.immediate(), ae();
	}, { deep: 1 }), {
		calculateVisibleItems: ae,
		containerRef: c,
		markerRef: l,
		computedItems: le,
		paddingTop: o,
		paddingBottom: s,
		scrollToIndex: ce,
		handleScroll: re,
		handleScrollend: k,
		handleItemResize: T
	};
}
function MC(e, t) {
	let n = e.length - 1, r = 0, i = 0, a = null, o = -1;
	if (e[n] < t) return n;
	for (; r <= n;) if (i = r + n >> 1, a = e[i], a > t) n = i - 1;
	else if (a < t) o = i, r = i + 1;
	else if (a === t) return i;
	else return r;
	return o;
}
// node_modules/vuetify/lib/components/VVirtualScroll/VVirtualScroll.js
var NC = Q({
	items: {
		type: Array,
		default: () => []
	},
	renderless: Boolean,
	...AC(),
	...Fm(),
	...ev()
}, "VVirtualScroll"), PC = $()({
	name: "VVirtualScroll",
	props: NC(),
	setup(e, { slots: t }) {
		let n = Im("VVirtualScroll"), { dimensionStyles: r } = tv(e), { calculateVisibleItems: i, containerRef: a, markerRef: o, handleScroll: s, handleScrollend: c, handleItemResize: l, scrollToIndex: u, paddingTop: d, paddingBottom: f, computedItems: p } = jC(e, /* @__PURE__ */ L(() => e.items));
		return Ch(() => e.renderless, () => {
			function e(e = !1) {
				let t = e ? "addEventListener" : "removeEventListener";
				Cf && (a.value === document.documentElement ? (document[t]("scroll", s, { passive: !0 }), document[t]("scrollend", c)) : (a.value?.[t]("scroll", s, { passive: !0 }), a.value?.[t]("scrollend", c)));
			}
			Qi(() => {
				a.value = ah(n.vnode.el, !0), e(!0);
			}), Fe(e);
		}), uh(() => {
			let n = p.value.map((n) => K(EC, {
				key: n.key,
				renderless: e.renderless,
				"onUpdate:height": (e) => l(n.index, e)
			}, { default: (e) => t.default?.({
				item: n.raw,
				index: n.index,
				...e
			}) }));
			return e.renderless ? G(V, null, [
				G("div", {
					ref: o,
					class: "v-virtual-scroll__spacer",
					style: { paddingTop: Z(d.value) }
				}, null),
				n,
				G("div", {
					class: "v-virtual-scroll__spacer",
					style: { paddingBottom: Z(f.value) }
				}, null)
			]) : G("div", {
				ref: a,
				class: j(["v-virtual-scroll", e.class]),
				onScrollPassive: s,
				onScrollend: c,
				style: A([r.value, e.style])
			}, [G("div", {
				ref: o,
				class: "v-virtual-scroll__container",
				style: {
					paddingTop: Z(d.value),
					paddingBottom: Z(f.value)
				}
			}, [n])]);
		}), {
			calculateVisibleItems: i,
			scrollToIndex: u
		};
	}
}), FC = 1e3;
function IC(e, t) {
	let n = null, r = -1;
	function i(t) {
		return I(e).find((e) => e.title === t || e.value === t);
	}
	z(() => I(e), () => {
		if (!n) return;
		let e = i(n);
		e && (n = null, t(e));
	});
	function a(e) {
		let a = i(e);
		if (a) return t(a);
		o(), n = e, r = window.setTimeout(o, FC);
	}
	function o() {
		n = null, clearTimeout(r);
	}
	return {
		autofill: a,
		resetAutofill: o
	};
}
// node_modules/vuetify/lib/components/VSelect/useFocusRepair.js
function LC(e, t, n) {
	return function(r) {
		return !r.relatedTarget && document.activeElement === document.body && e.value ? (requestAnimationFrame(() => {
			if (!e.value) return;
			let r = t();
			((r && fp(r)[0]) ?? n())?.focus({ preventScroll: !0 });
		}), !0) : !1;
	};
}
// node_modules/vuetify/lib/components/VSelect/useScrolling.js
function RC(e) {
	return !!e && e.type !== "divider" && e.type !== "subheader" && !e.props?.disabled;
}
function zC(e, t, n) {
	let r = e.length;
	for (let i = 0; i < r; i++) {
		let a = ((t + i * n) % r + r) % r;
		if (RC(e[a])) return a;
	}
	return -1;
}
function BC(e, t, n, r, i = {}) {
	let a = /* @__PURE__ */ P(!1), o, s = 0, c = null;
	function l(e) {
		cancelAnimationFrame(o), a.value = !0, o = requestAnimationFrame(() => {
			o = requestAnimationFrame(() => {
				a.value = !1;
			});
		});
	}
	async function u() {
		await new Promise((e) => requestAnimationFrame(e)), await new Promise((e) => requestAnimationFrame(e)), await new Promise((e) => requestAnimationFrame(e)), await new Promise((e) => {
			if (a.value) {
				let t = z(a, () => {
					t(), e();
				});
			} else e();
		});
	}
	function d() {
		return e.value?.$el;
	}
	function f(e) {
		return d()?.querySelector(`[aria-posinset="${e + 1}"]`) ?? null;
	}
	async function p(e, t = !0, r = "center") {
		if (e < 0) return !1;
		if (!t) {
			let t = f(e);
			return t?.focus({ preventScroll: !0 }), !!t;
		}
		let i = ++s, a = d();
		a?.contains(pp()) && a.focus({ preventScroll: !0 }), n.value?.scrollToIndex(e, r);
		let o = f(e), c = performance.now() + 500;
		for (; !o && performance.now() < c;) {
			if (await new Promise((e) => requestAnimationFrame(e)), i !== s) return !0;
			o = f(e);
		}
		return o?.focus({ preventScroll: !0 }), o && a && m(a, o, r), !!o;
	}
	function m(e, t, n) {
		let r = e.getBoundingClientRect().top + e.clientTop, i = e.clientHeight, { top: a, height: o } = t.getBoundingClientRect(), s = n === "start" ? a - r : n === "end" ? a + o - (r + i) : a + o / 2 - (r + i / 2);
		Math.abs(s) > 1 && (e.scrollTop += s);
	}
	async function h() {
		await p(zC(I(r), 0, 1)) || e.value?.focus("first");
	}
	async function g() {
		let t = I(r);
		await p(zC(t, t.length - 1, -1)) || e.value?.focus("last");
	}
	async function _(e, t = !1) {
		if (!I(i.noAutoScroll)) {
			let n = i.selectedIndex?.() ?? -1;
			if (n >= 0) {
				let i = t ? n : zC(I(r), n + e, e);
				return await p(i, !1) || p(i);
			}
		}
		if (e === 1) {
			let e = i.headerEl?.(), t = e && fp(e)[0];
			if (t) return t.focus();
		}
		if (zC(I(r), 0, 1) < 0) {
			let t = i.menuContentEl?.(), n = t ? fp(t) : [];
			return (e === 1 ? n[0] : n.at(-1))?.focus();
		}
		return e === 1 ? h() : g();
	}
	function v(e, t) {
		let n = e.key === "ArrowDown" ? 1 : e.key === "ArrowUp" ? -1 : null;
		if (!n) return !1;
		let r = t.value;
		return t.value = !0, d()?.contains(pp()) ? !1 : r ? (e.stopImmediatePropagation(), _(n), !0) : (y(n), !1);
	}
	function y(e) {
		c = e;
	}
	function b() {
		if (!c) return !1;
		let e = c;
		return c = null, _(e, !0), !0;
	}
	function x(e) {
		if (e.key !== "ArrowUp" && e.key !== "ArrowDown") return;
		let t = d(), n = pp();
		if (!t || !n || !t.contains(n)) return;
		let i = n.closest("[aria-posinset]");
		if (!i || !t.contains(i)) return;
		let a = t.querySelectorAll("[aria-posinset]");
		if (i !== (e.key === "ArrowUp" ? a[0] : a[a.length - 1])) return;
		let o = Number(i.getAttribute("aria-posinset"));
		if (!o) return;
		let s = e.key === "ArrowUp" ? -1 : 1, c = zC(I(r), o - 1 + s, s);
		c < 0 || c === o - 1 || (e.preventDefault(), e.stopImmediatePropagation(), p(c, !0, s === 1 ? "end" : "start"));
	}
	async function S(e) {
		if (e.key === "Tab") {
			t.value?.focus();
			return;
		}
		if (e.key === "Home" || e.key === "End") {
			e.preventDefault(), e.stopImmediatePropagation(), await (e.key === "Home" ? h() : g());
			return;
		}
		if (e.key !== "PageDown" && e.key !== "PageUp") return;
		let n = d();
		if (!n) return;
		await u();
		let r = n.querySelectorAll(":scope > :not(.v-virtual-scroll__spacer)");
		if (e.key === "PageDown") {
			let e = n.getBoundingClientRect().top;
			for (let t of r) if (t.getBoundingClientRect().top >= e) {
				t.focus();
				break;
			}
		} else {
			let e = n.getBoundingClientRect().bottom;
			for (let t of [...r].reverse()) if (t.getBoundingClientRect().bottom <= e) {
				t.focus();
				break;
			}
		}
	}
	return {
		listEvents: {
			onScrollPassive: l,
			onKeydownCapture: x,
			onKeydown: S
		},
		focusItem: p,
		focusFirstItem: h,
		focusLastItem: g,
		focusFromActivator: _,
		onActivatorKeydown: v,
		setPendingFocus: y,
		flushPendingFocus: b
	};
}
// node_modules/vuetify/lib/composables/openOnFocus.js
function VC(e, t, n) {
	let r = !1;
	z(e, (e) => {
		e || (r = !0, Zn(() => r = !1));
	}), z(t, (t) => {
		!t || r ? r = !1 : I(n) && (e.value = !0);
	});
}
// node_modules/vuetify/lib/components/VSelect/useSelectionMenu.js
function HC(e, t) {
	let n = wh(e, "menu"), r = X({
		get: () => n.value,
		set: (r) => {
			n.value && !r && t.vMenuRef.value?.ΨopenChildren.size || !r && e.menuProps?.persistent || r && I(t.menuDisabled) || (n.value = r);
		}
	});
	VC(r, t.isFocused, () => e.openOnFocus);
	function i() {
		e.multiple || e.menuProps?.closeOnContentClick === !1 || (r.value = !1);
	}
	return {
		menu: r,
		closeOnSelect: i
	};
}
// node_modules/vuetify/lib/composables/focusGroups.js
function UC({ groups: e, onLeave: t }) {
	function n(e) {
		return e.type === "list" ? e.contentRef.value?.$el : e.contentRef.value;
	}
	function r(e) {
		let t = n(e);
		return t ? fp(t) : [];
	}
	function i(n) {
		let i = n.target, o = n.shiftKey ? "backward" : "forward", s = e.map(r), c = e.map((e) => e.type === "list" ? e.contentRef.value?.$el : e.contentRef.value).findIndex((e) => e?.contains(i)), l = a(s, c, o, i);
		if (/* @__PURE__ */ Ku(l)) {
			let r = e[c], i = s[c];
			if (r.type === "list" || (o === "forward" ? i.at(-1) === n.target : i.at(0) === n.target)) {
				t();
				let e = pp();
				if (e) {
					let t = new KeyboardEvent("keydown", {
						key: "Tab",
						shiftKey: n.shiftKey,
						bubbles: !0,
						cancelable: !0
					});
					e.dispatchEvent(t), t.defaultPrevented && n.preventDefault();
				}
			}
		} else {
			n.preventDefault(), n.stopImmediatePropagation();
			let t = e[l];
			if (t.type === "list" && I(t.displayItemsCount) > 0) t.contentRef.value?.focus(0);
			else {
				let e = o === "forward";
				s[l].at(e ? 0 : -1).focus();
			}
		}
	}
	function a(t, n, r, i) {
		let a = e[n], o = t[n];
		if (a.type !== "list" && !(r === "forward" ? o.at(-1) === i : o.at(0) === i)) return null;
		let s = r === "forward" ? 1 : -1;
		for (let r = n + s; r >= 0 && r < e.length; r += s) {
			let n = e[r];
			if (t[r].length > 0 || n.type === "list" && I(n.displayItemsCount) > 0) return r;
		}
		return null;
	}
	return { onTabKeydown: i };
}
// node_modules/vuetify/lib/composables/filter.js
function WC(e) {
	return (t, n) => {
		if (/* @__PURE__ */ qu(t) || /* @__PURE__ */ qu(n)) return -1;
		if (!n.length) return 0;
		let r = /* @__PURE__ */ vd(t.toString(), n.toString(), {
			ignoreCase: !0,
			ignoreAccents: e,
			matchAll: !0
		});
		return r.length ? r : -1;
	};
}
function GC(e, t) {
	if (!(/* @__PURE__ */ qu(e) || /* @__PURE__ */ Hu(e) || e === -1)) return /* @__PURE__ */ Vu(e) ? [[e, e + t.length]] : Array.isArray(e[0]) ? e : [e];
}
var KC = Q({
	customFilter: Function,
	customKeyFilter: Object,
	filterKeys: [Array, String],
	filterMode: {
		type: String,
		default: "intersection"
	},
	ignoreAccents: [Boolean, String],
	noFilter: Boolean
}, "filter");
function qC(e, t, n) {
	let r = [], i = n?.default ?? WC(n?.ignoreAccents), a = n?.filterKeys ? qf(n.filterKeys) : !1, o = Object.keys(n?.customKeyFilter ?? {}).length;
	if (!e?.length) return r;
	let s = [];
	loop: for (let c = 0; c < e.length; c++) {
		let [l, u = l] = qf(e[c]), d = {}, f = {}, p = -1;
		if ((t || o > 0) && !n?.noFilter) {
			let e = !1;
			if (/* @__PURE__ */ Uu(l)) {
				if (l.type === "divider" || l.type === "subheader") {
					(s.at(-1)?.type !== "divider" || l.type !== "subheader") && (s = []), s.push({
						index: c,
						matches: {},
						type: l.type
					});
					continue;
				}
				let r = a || Object.keys(u);
				e = r.length === o;
				for (let e of r) {
					let r = Mf(u, e), a = n?.customKeyFilter?.[e];
					if (p = a ? a(r, t, l) : i(r, t, l), p !== -1 && p !== !1) a ? d[e] = GC(p, t) : f[e] = GC(p, t);
					else if (n?.filterMode === "every") continue loop;
				}
			} else p = i(l, t, l), p !== -1 && p !== !1 && (f.title = GC(p, t));
			let r = Object.keys(f).length, m = Object.keys(d).length;
			if (!r && !m || n?.filterMode === "union" && m !== o && !r || n?.filterMode === "intersection" && (m !== o || !r && o > 0 && !e)) continue;
		}
		s.length && (r.push(...s), s = []), r.push({
			index: c,
			matches: {
				...f,
				...d
			}
		});
	}
	return r;
}
var JC = /[^\p{L}\p{M}\p{N}]/u;
function YC(e, t) {
	let n = 0, r = (Array.isArray(e) ? e : [e]).map((e) => {
		let t = n;
		return n += String(e ?? "").length + 1, [t, n - 1];
	});
	if (t.some(([e, t]) => r.some((n) => n[0] === e && n[1] === t))) return 0;
	if (t.some(([e]) => r.some((t) => t[0] === e))) return 1;
	let i = String(e);
	return t.some(([e]) => JC.test(i[e - 1])) ? 2 : 3;
}
function XC(e, t, n) {
	let r = 0;
	return e.map((e) => {
		if (e.type) return {
			result: e,
			group: ++r,
			rank: -1,
			keyIndex: 0
		};
		let [i, a = i] = qf(t[e.index]), o = /* @__PURE__ */ Uu(i) ? n ? qf(n) : Object.keys(a) : ["title"], [s, c] = o.reduce((t, n, r) => {
			let o = e.matches[n];
			if (!o) return t;
			let s = YC(/* @__PURE__ */ Uu(i) ? Mf(a, n) : i, o);
			return s < t[0] ? [s, r] : t;
		}, [4, o.length]);
		return {
			result: e,
			group: r,
			rank: s,
			keyIndex: c
		};
	}).sort((e, t) => e.group - t.group || e.rank - t.rank || e.keyIndex - t.keyIndex).map(({ result: e }) => e);
}
function ZC(e, t, n, r) {
	let i = /* @__PURE__ */ P([]), a = /* @__PURE__ */ P(/* @__PURE__ */ new Map()), o = X(() => r?.transform ? F(t).map((e) => [e, r.transform(e)]) : F(t));
	wr(() => {
		let s = /* @__PURE__ */ zu(n) ? n() : F(n), c = !/* @__PURE__ */ Bu(s) && !/* @__PURE__ */ Vu(s) ? "" : String(s), l = qC(o.value, c, {
			customKeyFilter: {
				...e.customKeyFilter,
				...F(r?.customKeyFilter)
			},
			default: e.customFilter,
			filterKeys: e.filterKeys,
			filterMode: e.filterMode,
			ignoreAccents: e.ignoreAccents,
			noFilter: e.noFilter
		});
		c && e.filteredOrder === "prefix" && (l = XC(l, o.value, e.filterKeys));
		let u = F(t), d = [], f = /* @__PURE__ */ new Map();
		l.forEach(({ index: e, matches: t }) => {
			let n = u[e];
			d.push(n), /* @__PURE__ */ Ju(n.value) || f.set(n.value, t);
		}), i.value = d, a.value = f;
	});
	function s(e) {
		return a.value.get(e.value);
	}
	return {
		filteredItems: i,
		filteredMatches: a,
		getMatches: s
	};
}
// node_modules/vuetify/lib/composables/menuActivator.js
var QC = Q({
	closeText: {
		type: String,
		default: "$vuetify.close"
	},
	openText: {
		type: String,
		default: "$vuetify.open"
	}
}, "autocomplete");
function $C(e, t) {
	let n = oi(), r = X(() => `menu-${n}`);
	return {
		menuId: r,
		ariaExpanded: /* @__PURE__ */ L(() => I(t)),
		ariaControls: /* @__PURE__ */ L(() => r.value)
	};
}
// node_modules/vuetify/lib/components/VSelect/VSelect.js
var ew = Q({
	chips: Boolean,
	closableChips: Boolean,
	eager: Boolean,
	form: String,
	hideNoData: Boolean,
	hideSelected: Boolean,
	listProps: { type: Object },
	menu: Boolean,
	menuElevation: [Number, String],
	menuIcon: {
		type: fh,
		default: "$dropdown"
	},
	menuProps: { type: Object },
	multiple: Boolean,
	noDataText: {
		type: String,
		default: "$vuetify.noDataText"
	},
	openOnClear: Boolean,
	openOnFocus: Boolean,
	itemColor: String,
	noAutoScroll: Boolean,
	...QC(),
	...Ux({ itemChildren: !1 })
}, "Select"), tw = Q({
	search: String,
	...KC({ filterKeys: ["title"] }),
	...ew(),
	...Hf(CC({
		modelValue: null,
		role: "combobox"
	}), ["validationValue", "dirty"]),
	...gv({ transition: { component: W_ } })
}, "VSelect"), nw = $()({
	name: "VSelect",
	props: tw(),
	emits: {
		"update:focused": (e) => !0,
		"update:modelValue": (e) => !0,
		"update:menu": (e) => !0,
		"update:search": (e) => !0,
		"item:added": (e) => !0,
		"item:removed": (e) => !0
	},
	setup(e, { emit: t, slots: n }) {
		let { t: r } = zh(), { elevationClasses: i } = Ev(/* @__PURE__ */ L(() => e.menuElevation)), a = /* @__PURE__ */ N(), o = /* @__PURE__ */ N(), s = /* @__PURE__ */ N(), c = /* @__PURE__ */ N(), l = /* @__PURE__ */ N(), u = /* @__PURE__ */ N(), { items: d, transformIn: f, transformOut: p } = qx(e), { autofill: m, resetAutofill: h } = IC(d, (e) => be(e)), g = wh(e, "search", ""), { filteredItems: _, getMatches: v } = ZC(e, d, () => g.value), y = wh(e, "modelValue", [], (e) => f(e === null ? [null] : qf(e)), (t) => {
			let n = p(t);
			return e.multiple ? n : n[0] ?? null;
		}), b = X(() => /* @__PURE__ */ zu(e.counterValue) ? e.counterValue(y.value) : /* @__PURE__ */ Vu(e.counterValue) ? e.counterValue : y.value.length), x = zb(e), S = X(() => y.value.map((e) => e.value)), C = /* @__PURE__ */ P(!1), w = /* @__PURE__ */ L(() => e.closableChips && !x.isReadonly.value && !x.isDisabled.value), T = Wm("VChip"), { InputIcon: E } = Nb(e), D = "", ee = 0, te, ne = !1, O = X(() => {
			let t = g.value ? _.value : d.value;
			return e.hideSelected ? t.filter((t) => !y.value.some((n) => (e.valueComparator || Qm)(n, t))) : t;
		}), re = X(() => e.hideNoData && !O.value.length || x.isReadonly.value || x.isDisabled.value), { menu: k, closeOnSelect: ie } = HC(e, {
			vMenuRef: o,
			menuDisabled: re,
			isFocused: C
		}), { menuId: ae, ariaExpanded: oe, ariaControls: se } = $C(e, k), ce = X(() => ({
			...e.menuProps,
			activatorProps: {
				...e.menuProps?.activatorProps || {},
				"aria-haspopup": "listbox"
			}
		})), { listEvents: le, focusItem: ue, focusFirstItem: de, focusLastItem: fe, onActivatorKeydown: pe, setPendingFocus: A, flushPendingFocus: me } = BC(s, a, u, O, {
			selectedIndex: we,
			menuContentEl: () => o.value?.contentEl,
			noAutoScroll: () => e.noAutoScroll
		}), he = LC(k, () => o.value?.contentEl, () => a.value?.controlRef), { onTabKeydown: ge } = UC({
			groups: [
				{
					type: "element",
					contentRef: c
				},
				{
					type: "list",
					contentRef: s,
					displayItemsCount: () => O.value.length
				},
				{
					type: "element",
					contentRef: l
				}
			],
			onLeave: () => {
				k.value = !1, a.value?.focus();
			}
		});
		function _e(t) {
			e.openOnClear && (k.value = !0);
		}
		function j() {
			re.value || (ne = !1, A(null), k.value = !k.value);
		}
		function ve(e) {
			e.key === "Tab" && ge(e), s.value?.$el.contains(e.target) && Cp(e) && ye(e);
		}
		function ye(n) {
			if (!n.key || x.isReadonly.value) return;
			switch (n.key) {
				case "Escape":
				case "Tab":
					k.value = !1;
					break;
				case "Enter":
				case " ":
					n.preventDefault(), ne = !0, k.value = !0;
					break;
				case "ArrowDown":
				case "ArrowUp":
					if (n.preventDefault(), ne = !0, pe(n, k)) return;
					break;
				case "Home":
					n.preventDefault(), k.value && de();
					break;
				case "End":
					n.preventDefault(), k.value && fe();
					break;
				case "Backspace":
					if (!e.clearable) break;
					n.preventDefault();
					for (let e of y.value) t("item:removed", e);
					y.value = [], _e(n);
					return;
			}
			if (!Cp(n)) return;
			let r = performance.now();
			r - te > 1e3 && (D = "", ee = 0), D += n.key.toLowerCase(), te = r;
			let i = O.value;
			function a() {
				let e = o();
				return e || D.at(-1) === D.at(-2) && (D = D.slice(0, -1), ee++, e = o(), e) || (ee = 0, e = o(), e) ? e : (D = n.key.toLowerCase(), o());
			}
			function o() {
				for (let e = ee; e < i.length; e++) {
					let t = i[e];
					if (t.title.toLowerCase().startsWith(D)) return [t, e];
				}
			}
			let s = a();
			if (!s) return;
			let [c, l] = s;
			ee = l, k.value ? (e.multiple || be(c, !0, !1), ue(l)) : e.multiple || be(c, !0);
		}
		function be(n, r = !0, i = !0) {
			if (n.props.disabled) return;
			let a = e.valueComparator || Qm;
			if (e.multiple) {
				let e = y.value.findIndex((e) => a(e.value, n.value)), i = r ?? !~e;
				if (~e) {
					let r = i ? [...y.value, n] : [...y.value], [a] = r.splice(e, 1);
					i || t("item:removed", a), y.value = r;
				} else i && (t("item:added", n), y.value = [...y.value, n]);
			} else {
				let e = r !== !1, o = y.value[0];
				e ? (o && !a(o.value, n.value) ? (t("item:removed", o), t("item:added", n)) : o || t("item:added", n), y.value = [n]) : (o && t("item:removed", o), y.value = []), i && Zn(() => ie());
			}
		}
		let xe = 0;
		function Se() {
			xe = performance.now();
		}
		function Ce(e) {
			let t = e.target;
			a.value?.$el.contains(t) || (k.value = !1);
			let n = e.relatedTarget;
			(o.value?.contentEl?.contains(n) || !n && performance.now() - xe < 10) && (C.value = !0);
		}
		function we() {
			return O.value.findIndex((t) => y.value.some((n) => (e.valueComparator || Qm)(n.value, t.value)));
		}
		async function Te() {
			if (e.eager && u.value?.calculateVisibleItems(), !s.value || !C.value || me() || s.value.$el?.contains(pp())) return;
			let t = we();
			t >= 0 && await ue(t, !e.noAutoScroll) || ne && de();
		}
		function Ee() {
			g.value = "", C.value && (o.value?.contentEl?._clickOutside?.lastMousedownWasOutside ? C.value = !1 : a.value?.focus());
		}
		function De(e) {
			C.value = !0;
		}
		function M(e) {
			if (!a.value?.$el.contains(e.relatedTarget) && !e.currentTarget.contains(e.relatedTarget)) {
				if (he(e)) return;
				C.value = !1;
			}
		}
		let Oe = !1;
		function ke(e) {
			Oe = yp(e);
		}
		function Ae(e) {
			if (e == null) {
				for (let e of y.value) t("item:removed", e);
				y.value = [];
			} else Oe ? m(e) : a.value && (a.value.value = "");
		}
		return z(C, (e) => e && h()), z(k, (t) => {
			if (t || (ne = !1, A(null)), !e.hideSelected && k.value && y.value.length) {
				let t = we();
				Cf && !e.noAutoScroll && window.requestAnimationFrame(() => {
					t >= 0 && u.value?.scrollToIndex(t, "center");
				});
			}
		}), z(d, (t, n) => {
			k.value || C.value && e.hideNoData && !n.length && t.length && (k.value = !0);
		}), uh(() => {
			let t = !!(e.chips || n.chip), d = !!(!e.hideNoData || O.value.length || n["prepend-item"] || n["append-item"] || n["no-data"]), f = y.value.length > 0, p = wC.filterProps(e), m = f || !C.value && e.label && !e.persistentPlaceholder ? void 0 : e.placeholder, h = {
				search: g,
				filteredItems: _.value
			};
			return K(wC, Y({ ref: a }, p, {
				modelValue: y.value.map((e) => e.props.title).join(", "),
				name: void 0,
				"onUpdate:modelValue": Ae,
				focused: C.value,
				"onUpdate:focused": (e) => C.value = e,
				validationValue: y.externalValue,
				counterValue: b.value,
				dirty: f,
				class: [
					"v-select",
					{
						"v-select--active-menu": k.value,
						"v-select--chips": !!e.chips,
						[`v-select--${e.multiple ? "multiple" : "single"}`]: !0,
						"v-select--selected": y.value.length,
						"v-select--selection-slot": !!n.selection
					},
					e.class
				],
				style: e.style,
				inputmode: "none",
				placeholder: m,
				"onClick:clear": _e,
				"onMousedown:control": j,
				onBlur: Ce,
				onKeydown: ye,
				onInputCapture: ke,
				"aria-expanded": oe.value,
				"aria-controls": se.value
			}), {
				...n,
				default: ({ id: a }) => G(V, null, [
					S.value.map((t, n) => G("input", {
						key: n,
						type: "hidden",
						name: e.name,
						value: t,
						form: e.form
					}, null)),
					K(lC, Y({
						id: ae.value,
						ref: o,
						modelValue: k.value,
						"onUpdate:modelValue": (e) => k.value = e,
						activator: "parent",
						captureFocus: !1,
						openOnArrow: !1,
						disabled: re.value,
						_disableKeys: !0,
						eager: e.eager,
						maxHeight: 310,
						openOnClick: !1,
						closeOnContentClick: !1,
						transition: e.transition,
						onAfterEnter: Te,
						onAfterLeave: Ee
					}, ce.value, { contentClass: [
						"v-select__content",
						i.value,
						ce.value.contentClass
					] }), { default: () => [K(dC, {
						onFocusin: De,
						onFocusout: M,
						onKeydown: ve,
						onMousedown: Se
					}, { default: () => [
						n["menu-header"] && G("header", { ref: c }, [n["menu-header"](h)]),
						d && K($x, Y({
							key: "select-list",
							ref: s,
							class: "v-list--navigable",
							selected: S.value,
							selectStrategy: e.multiple ? "independent" : "single-independent",
							tabindex: "-1",
							selectable: !!O.value.length,
							"aria-live": "polite",
							"aria-labelledby": `${a.value}-label`,
							"aria-multiselectable": e.multiple,
							color: e.itemColor ?? e.color
						}, le, e.listProps), { default: () => [
							n["prepend-item"]?.(),
							!O.value.length && !e.hideNoData && (n["no-data"]?.() ?? K(Rx, {
								key: "no-data",
								title: r(e.noDataText)
							}, null)),
							K(PC, {
								ref: u,
								renderless: !0,
								items: O.value,
								itemKey: "value"
							}, { default: ({ item: t, index: r, itemRef: i }) => {
								let a = Tp(t.props), o = Y(t.props, {
									ref: i,
									key: t.value,
									onClick: () => be(t, null),
									"aria-posinset": r + 1,
									"aria-setsize": O.value.length
								});
								return t.type === "divider" ? n.divider?.({
									props: t.raw,
									index: r
								}) ?? K(ox, Y(t.props, {
									ref: i,
									key: `divider-${r}`
								}), null) : t.type === "subheader" ? n.subheader?.({
									props: t.raw,
									index: r
								}) ?? K(Bx, Y(t.props, {
									ref: i,
									key: `subheader-${r}`
								}), null) : n.item?.({
									item: t.raw,
									internalItem: t,
									index: r,
									props: o
								}) ?? K(Rx, Y(o, { role: "option" }), {
									prepend: ({ isSelected: n }) => G(V, null, [
										e.multiple && !e.hideSelected ? K(Mb, {
											key: t.value,
											modelValue: n,
											ripple: !1,
											tabindex: "-1",
											"aria-hidden": !0,
											onClick: (e) => e.preventDefault()
										}, null) : void 0,
										a.prependAvatar && K(yb, { image: a.prependAvatar }, null),
										a.prependIcon && K(sy, { icon: a.prependIcon }, null)
									]),
									title: () => g.value ? K(sx, {
										text: t.title,
										matches: v(t)?.title,
										markClass: "v-select__mask",
										matchAll: !0,
										ignoreCase: !0
									}, null) : t.title
								});
							} }),
							n["append-item"]?.()
						] }),
						n["menu-footer"] && G("footer", { ref: l }, [n["menu-footer"](h)])
					] })] }),
					y.value.map((r, i) => {
						function a(e) {
							e.stopPropagation(), e.preventDefault(), be(r, !1);
						}
						let o = Y(rx.filterProps(r.props), {
							"onClick:close": a,
							onKeydown(e) {
								(e.key === "Enter" || e.key === " ") && (e.preventDefault(), e.stopPropagation(), a(e));
							},
							onMousedown(e) {
								e.preventDefault(), e.stopPropagation();
							},
							modelValue: !0,
							"onUpdate:modelValue": void 0
						}), s = t ? !!n.chip : !!n.selection, c = s ? bp(t ? n.chip({
							item: r.raw,
							internalItem: r,
							index: i,
							props: o
						}) : n.selection({
							item: r.raw,
							internalItem: r,
							index: i
						})) : void 0;
						if (!s || c) return G("div", {
							key: r.value,
							class: "v-select__selection"
						}, [t ? n.chip ? K($_, {
							key: "chip-defaults",
							defaults: { VChip: {
								closable: w.value,
								size: T.value?.size ?? "small",
								text: r.title
							} }
						}, { default: () => [c] }) : K(rx, Y({
							key: "chip",
							closable: w.value,
							size: T.value?.size ?? "small",
							text: r.title,
							disabled: r.props.disabled
						}, o), null) : c ?? G("span", { class: "v-select__selection-text" }, [r.title, e.multiple && i < y.value.length - 1 && G("span", { class: "v-select__selection-comma" }, [q(",")])])]);
					})
				]),
				"append-inner": (...t) => G(V, null, [
					n["append-inner"]?.(...t),
					e.menuIcon ? K(sy, {
						class: "v-select__menu-icon",
						color: a.value?.fieldIconColor,
						icon: e.menuIcon,
						"aria-hidden": !0
					}, null) : void 0,
					e.appendInnerIcon && K(E, {
						key: "append-icon",
						name: "appendInner",
						color: t[0].iconColor.value
					}, null)
				])
			});
		}), Ab({
			isFocused: C,
			menu: k,
			search: g,
			filteredItems: _,
			select: be
		}, a);
	}
}), rw = Q({
	fullscreen: Boolean,
	scrollable: Boolean,
	...Hf(oC({
		captureFocus: !0,
		location: "center center",
		origin: "center center",
		scrollStrategy: "block",
		transition: { component: W_ },
		zIndex: 2400,
		retainFocus: !0
	}), ["disableInitialFocus"])
}, "VDialog"), iw = $()({
	name: "VDialog",
	props: rw(),
	emits: {
		"update:modelValue": (e) => !0,
		"click:outside": (e) => !0,
		afterEnter: () => !0,
		afterLeave: () => !0
	},
	setup(e, { emit: t, slots: n }) {
		let r = wh(e, "modelValue"), { scopeId: i } = qS(), a = /* @__PURE__ */ N();
		function o() {
			t("afterEnter"), (e.scrim || e.retainFocus) && a.value?.contentEl && !a.value.contentEl.contains(pp()) && a.value.contentEl.focus({ preventScroll: !0 });
		}
		function s() {
			t("afterLeave");
		}
		return z(r, async (e) => {
			e || (await Zn(), a.value?.activatorEl?.focus({ preventScroll: !0 }));
		}), uh(() => {
			let c = sC.filterProps(e), l = Y({ "aria-haspopup": "dialog" }, e.activatorProps), u = Y({ tabindex: -1 }, e.contentProps), d = e.fullscreen ? _p : e.locationStrategy;
			return K(sC, Y({
				ref: a,
				class: [
					"v-dialog",
					{
						"v-dialog--fullscreen": e.fullscreen,
						"v-dialog--scrollable": e.scrollable
					},
					e.class
				],
				style: e.style
			}, c, {
				modelValue: r.value,
				"onUpdate:modelValue": (e) => r.value = e,
				"aria-modal": "true",
				activatorProps: l,
				contentProps: u,
				height: e.fullscreen ? void 0 : e.height,
				width: e.fullscreen ? void 0 : e.width,
				maxHeight: e.fullscreen ? void 0 : e.maxHeight,
				maxWidth: e.fullscreen ? void 0 : e.maxWidth,
				locationStrategy: d,
				role: "dialog",
				onAfterEnter: o,
				onAfterLeave: s,
				"onClick:outside": (e) => t("click:outside", e)
			}, i), {
				activator: n.activator,
				default: (...e) => K($_, { root: "VDialog" }, { default: () => [n.default?.(...e)] })
			});
		}), Ab({}, a);
	}
}), aw = Q({
	...Fm(),
	...F_()
}, "VCardActions"), ow = $()({
	name: "VCardActions",
	props: aw(),
	setup(e, { slots: t }) {
		return Um({ VBtn: {
			slim: !0,
			variant: "text"
		} }), uh(() => K(e.tag, {
			class: j(["v-card-actions", e.class]),
			style: A(e.style)
		}, t)), {};
	}
}), sw = Q({
	opacity: [Number, String],
	...Fm(),
	...F_()
}, "VCardSubtitle"), cw = $()({
	name: "VCardSubtitle",
	props: sw(),
	setup(e, { slots: t }) {
		return uh(() => K(e.tag, {
			class: j(["v-card-subtitle", e.class]),
			style: A([{ "--v-card-subtitle-opacity": e.opacity }, e.style])
		}, t)), {};
	}
}), lw = Ym("v-card-title"), uw = Q({
	appendAvatar: String,
	appendIcon: fh,
	prependAvatar: String,
	prependIcon: fh,
	subtitle: {
		type: [
			String,
			Number,
			Boolean
		],
		default: void 0
	},
	title: {
		type: [
			String,
			Number,
			Boolean
		],
		default: void 0
	},
	...Fm(),
	...zv(),
	...F_()
}, "VCardItem"), dw = $()({
	name: "VCardItem",
	props: uw(),
	setup(e, { slots: t }) {
		return uh(() => {
			let n = !!(e.prependAvatar || e.prependIcon), r = !!(n || t.prepend), i = !!(e.appendAvatar || e.appendIcon), a = !!(i || t.append), o = !!(e.title != null || t.title), s = !!(e.subtitle != null || t.subtitle);
			return K(e.tag, {
				class: j(["v-card-item", e.class]),
				style: A(e.style)
			}, { default: () => [
				r && G("div", {
					key: "prepend",
					class: "v-card-item__prepend"
				}, [t.prepend ? K($_, {
					key: "prepend-defaults",
					disabled: !n,
					defaults: {
						VAvatar: {
							density: e.density,
							image: e.prependAvatar
						},
						VIcon: {
							density: e.density,
							icon: e.prependIcon
						}
					}
				}, t.prepend) : G(V, null, [e.prependAvatar && K(yb, {
					key: "prepend-avatar",
					density: e.density,
					image: e.prependAvatar
				}, null), e.prependIcon && K(sy, {
					key: "prepend-icon",
					density: e.density,
					icon: e.prependIcon
				}, null)])]),
				G("div", { class: "v-card-item__content" }, [
					o && K(lw, { key: "title" }, { default: () => [t.title?.() ?? M(e.title)] }),
					s && K(cw, { key: "subtitle" }, { default: () => [t.subtitle?.() ?? M(e.subtitle)] }),
					t.default?.()
				]),
				a && G("div", {
					key: "append",
					class: "v-card-item__append"
				}, [t.append ? K($_, {
					key: "append-defaults",
					disabled: !i,
					defaults: {
						VAvatar: {
							density: e.density,
							image: e.appendAvatar
						},
						VIcon: {
							density: e.density,
							icon: e.appendIcon
						}
					}
				}, t.append) : G(V, null, [e.appendIcon && K(sy, {
					key: "append-icon",
					density: e.density,
					icon: e.appendIcon
				}, null), e.appendAvatar && K(yb, {
					key: "append-avatar",
					density: e.density,
					image: e.appendAvatar
				}, null)])])
			] });
		}), {};
	}
}), fw = Q({
	opacity: [Number, String],
	...Fm(),
	...F_()
}, "VCardText"), pw = $()({
	name: "VCardText",
	props: fw(),
	setup(e, { slots: t }) {
		return uh(() => K(e.tag, {
			class: j(["v-card-text", e.class]),
			style: A([{ "--v-card-text-opacity": e.opacity }, e.style])
		}, t)), {};
	}
}), mw = Q({
	appendAvatar: String,
	appendIcon: fh,
	disabled: Boolean,
	flat: Boolean,
	hover: Boolean,
	image: String,
	link: {
		type: Boolean,
		default: void 0
	},
	prependAvatar: String,
	prependIcon: fh,
	ripple: {
		type: [Boolean, Object],
		default: !0
	},
	subtitle: {
		type: [
			String,
			Number,
			Boolean
		],
		default: void 0
	},
	text: {
		type: [
			String,
			Number,
			Boolean
		],
		default: void 0
	},
	title: {
		type: [
			String,
			Number,
			Boolean
		],
		default: void 0
	},
	...Cv(),
	...Fm(),
	...zv(),
	...ev(),
	...Tv(),
	...wy(),
	...Ov(),
	...Oy(),
	...mv(),
	...Ny(),
	...F_(),
	...a_(),
	...Kv({ variant: "elevated" })
}, "VCard"), hw = $()({
	name: "VCard",
	directives: { vRipple: ib },
	props: mw(),
	setup(e, { attrs: t, slots: n }) {
		let { themeClasses: r } = __(e), { borderClasses: i } = wv(e), { colorClasses: a, colorStyles: o, variantClasses: s } = qv(e), { densityClasses: c } = Bv(e), { dimensionStyles: l } = tv(e), { elevationClasses: u } = Ev(e), { loaderClasses: d } = Ty(e), { locationStyles: f } = kv(e), { positionClasses: p } = ky(e), { roundedClasses: m, roundedStyles: h } = hv(e), g = My(e, t), _ = /* @__PURE__ */ P(void 0);
		return z(() => e.loading, (e, t) => {
			_.value = !e && /* @__PURE__ */ Bu(t) ? t : /* @__PURE__ */ Hu(e) ? void 0 : e;
		}, { immediate: !0 }), uh(() => {
			let t = e.link !== !1 && g.isLink.value, v = !e.disabled && e.link !== !1 && (e.link || g.isClickable.value), y = t ? "a" : e.tag, b = !!(n.title || e.title != null), x = !!(n.subtitle || e.subtitle != null), S = b || x, C = !!(n.append || e.appendAvatar || e.appendIcon), w = !!(n.prepend || e.prependAvatar || e.prependIcon), T = !!(n.image || e.image), E = S || w || C, D = !!(n.text || e.text != null);
			return _r(K(y, Y(g.linkProps, {
				class: [
					"v-card",
					{
						"v-card--disabled": e.disabled,
						"v-card--flat": e.flat,
						"v-card--hover": e.hover && !(e.disabled || e.flat),
						"v-card--link": v
					},
					r.value,
					i.value,
					a.value,
					c.value,
					u.value,
					d.value,
					p.value,
					m.value,
					s.value,
					e.class
				],
				style: [
					o.value,
					l.value,
					f.value,
					{ "--v-card-height": Z(e.height) },
					h.value,
					e.style
				],
				onClick: v && g.navigate.value,
				tabindex: e.disabled ? -1 : void 0
			}), { default: () => [
				T && G("div", {
					key: "image",
					class: "v-card__image"
				}, [n.image ? K($_, {
					key: "image-defaults",
					disabled: !e.image,
					defaults: { VImg: {
						cover: !0,
						src: e.image
					} }
				}, n.image) : K(Sv, {
					key: "image-img",
					cover: !0,
					src: e.image
				}, null)]),
				K(Ey, {
					name: "v-card",
					active: !!e.loading,
					color: _.value
				}, { default: n.loader }),
				E && K(dw, {
					key: "item",
					prependAvatar: e.prependAvatar,
					prependIcon: e.prependIcon,
					title: e.title,
					subtitle: e.subtitle,
					appendAvatar: e.appendAvatar,
					appendIcon: e.appendIcon
				}, {
					default: n.item,
					prepend: n.prepend,
					title: n.title,
					subtitle: n.subtitle,
					append: n.append
				}),
				D && K(pw, { key: "text" }, { default: () => [n.text?.() ?? e.text] }),
				n.default?.(),
				n.actions && K(ow, null, { default: n.actions }),
				Gv(v, "v-card")
			] }), [[ib, v && e.ripple]]);
		}), {};
	}
}), gw = (e, t) => {
	let { touchstartX: n, touchendX: r, touchstartY: i, touchendY: a } = e, o = .5;
	e.offsetX = r - n, e.offsetY = a - i, !t.x && Math.abs(e.offsetY) < o * Math.abs(e.offsetX) && (e.left && r < n - 16 && e.left(e), e.right && r > n + 16 && e.right(e)), !t.y && Math.abs(e.offsetX) < o * Math.abs(e.offsetY) && (e.up && a < i - 16 && e.up(e), e.down && a > i + 16 && e.down(e));
};
function _w(e) {
	let t = [];
	for (let n = e instanceof Element ? e : null; n; n = n.parentElement) t.push([
		n,
		n.scrollLeft,
		n.scrollTop
	]);
	return () => ({
		x: t.some(([e, t]) => e.scrollLeft !== t),
		y: t.some(([e, , t]) => e.scrollTop !== t)
	});
}
function vw(e, t) {
	let n = e.changedTouches[0];
	t.touchstartX = n.clientX, t.touchstartY = n.clientY, t.start?.({
		originalEvent: e,
		...t
	});
}
function yw(e, t, n) {
	let r = e.changedTouches[0];
	t.touchendX = r.clientX, t.touchendY = r.clientY, t.end?.({
		originalEvent: e,
		...t
	}), gw(t, n);
}
function bw(e, t) {
	let n = e.changedTouches[0];
	t.touchmoveX = n.clientX, t.touchmoveY = n.clientY, t.move?.({
		originalEvent: e,
		...t
	});
}
function xw(e = {}) {
	let t = {
		touchstartX: 0,
		touchstartY: 0,
		touchendX: 0,
		touchendY: 0,
		touchmoveX: 0,
		touchmoveY: 0,
		offsetX: 0,
		offsetY: 0,
		left: e.left,
		right: e.right,
		up: e.up,
		down: e.down,
		start: e.start,
		move: e.move,
		end: e.end
	}, n = () => ({
		x: !1,
		y: !1
	});
	return {
		touchstart: (e) => {
			n = _w(e.target), vw(e, t);
		},
		touchend: (e) => yw(e, t, n()),
		touchmove: (e) => bw(e, t)
	};
}
function Sw(e, t) {
	let n = t.value, r = n?.parent ? e.parentElement : e, i = n?.options ?? { passive: !0 }, a = t.instance?.$.uid;
	if (!n || !r || a === void 0) return;
	let o = xw(t.value);
	r._touchHandlers = r._touchHandlers ?? Object.create(null), r._touchHandlers[a] = o, Rf(o).forEach((e) => {
		r.addEventListener(e, o[e], i);
	});
}
function Cw(e, t) {
	let n = t.value?.parent ? e.parentElement : e, r = t.instance?.$.uid;
	if (!n?._touchHandlers || r === void 0) return;
	let i = n._touchHandlers[r];
	i && (Rf(i).forEach((e) => {
		n.removeEventListener(e, i[e]);
	}), delete n._touchHandlers[r], Rf(n._touchHandlers).length || delete n._touchHandlers);
}
function ww(e, t) {
	t.value !== t.oldValue && (Cw(e, {
		...t,
		value: t.oldValue
	}), Sw(e, t));
}
var Tw = {
	mounted: Sw,
	unmounted: Cw,
	updated: ww
}, Ew = Symbol.for("vuetify:v-window"), Dw = Symbol.for("vuetify:v-window-group"), Ow = Q({
	continuous: Boolean,
	nextIcon: {
		type: [
			Boolean,
			String,
			Function,
			Object
		],
		default: "$next"
	},
	prevIcon: {
		type: [
			Boolean,
			String,
			Function,
			Object
		],
		default: "$prev"
	},
	reverse: Boolean,
	showArrows: {
		type: [Boolean, String],
		validator: (e) => /* @__PURE__ */ Hu(e) || e === "hover"
	},
	verticalArrows: [Boolean, String],
	wheel: Boolean,
	touch: {
		type: [Object, Boolean],
		default: void 0
	},
	direction: {
		type: String,
		default: "horizontal"
	},
	modelValue: null,
	disabled: Boolean,
	selectedClass: {
		type: String,
		default: "v-window-item--active"
	},
	mandatory: {
		type: [Boolean, String],
		default: "force"
	},
	crossfade: Boolean,
	transitionDuration: Number,
	...Fm(),
	...F_(),
	...a_()
}, "VWindow"), kw = $()({
	name: "VWindow",
	directives: { vTouch: Tw },
	props: Ow(),
	emits: { "update:modelValue": (e) => !0 },
	setup(e, { slots: t }) {
		let { themeClasses: n } = __(e), { isRtl: r } = Hh(), { t: i } = zh(), a = $v(e, Dw), { prev: o, next: s } = a, c = 0;
		function l(e, t) {
			e(), c = t, Zn(() => {
				c = 0;
			});
		}
		a.prev = () => l(o, -1), a.next = () => l(s, 1);
		let u = /* @__PURE__ */ N(), d = X(() => r.value ? !e.reverse : e.reverse), f = /* @__PURE__ */ P(!1), p = X(() => e.crossfade ? "v-window-crossfade-transition" : `v-window-${e.direction === "vertical" ? "y" : "x"}${((e.direction === "vertical" ? e.reverse : d.value) ? !f.value : f.value) ? "-reverse" : ""}-transition`), m = /* @__PURE__ */ P(0), h = /* @__PURE__ */ N(void 0), g = X(() => a.items.value.findIndex((e) => a.selected.value.includes(e.id)));
		z(g, (e, t) => {
			let n, r = {
				left: 0,
				top: 0
			};
			Cf && t >= 0 && (n = ah(u.value), r.left = n?.scrollLeft, r.top = n?.scrollTop), f.value = c ? c < 0 : e < t, Zn(() => {
				Cf && n && (n.scrollTop !== r.top && n.scrollTo({
					...r,
					behavior: "instant"
				}), requestAnimationFrame(() => {
					n && n.scrollTop !== r.top && n.scrollTo({
						...r,
						behavior: "instant"
					});
				}));
			});
		}, { flush: "sync" }), yr(Ew, {
			transition: p,
			isReversed: f,
			transitionCount: m,
			transitionHeight: h,
			transitionDuration: /* @__PURE__ */ L(() => Df() ? void 0 : Z(e.transitionDuration, "ms")),
			rootRef: u
		});
		let _ = /* @__PURE__ */ L(() => e.continuous || g.value !== 0), v = /* @__PURE__ */ L(() => e.continuous || g.value !== a.items.value.length - 1);
		function y() {
			_.value && a.prev();
		}
		function b() {
			v.value && a.next();
		}
		let x = -1, S, C = 0, w = !1;
		function T() {
			window.clearTimeout(x), x = window.setTimeout(() => {
				x = -1;
			}, 150);
		}
		function E(e, t, n) {
			if (e && u.value?.contains(e)) for (let r = e; r && r !== u.value; r = r.parentElement) {
				let e = window.getComputedStyle(r), i = t ? e.overflowY : e.overflowX;
				if (i !== "auto" && i !== "scroll") continue;
				let a = t ? r.scrollHeight - r.clientHeight : r.scrollWidth - r.clientWidth, o = t ? r.scrollTop : r.scrollLeft + (e.direction === "rtl" ? a : 0);
				if (n > 0 ? o < a - 1 : o >= 1) return r;
			}
		}
		function D(t) {
			if (!e.wheel || e.disabled || t.defaultPrevented || a.items.value.length < 2) return;
			let n = e.direction === "vertical", r = n ? t.shiftKey ? 0 : t.deltaY : t.deltaX || (t.shiftKey ? t.deltaY : 0);
			if (!r) return;
			let i = performance.now();
			i - C > 500 && (w = !1), C = i;
			let o = !t.target.getClientRects().length, s = x >= 0 || m.value > 0;
			if (s || (S = E(o ? document.elementFromPoint(t.clientX, t.clientY) : t.target, n, r)), S) {
				if (o || w) {
					t.preventDefault();
					let e = t.deltaMode === 1 ? 16 : t.deltaMode === 2 ? n ? S.clientHeight : S.clientWidth : 1;
					S.scrollBy({ [n ? "top" : "left"]: r * e });
				}
				T();
				return;
			}
			let c = !n && d.value ? -r : r;
			((c > 0 ? v.value : _.value) || s) && (t.preventDefault(), T(), s || (w = !0, c > 0 ? b() : y()));
		}
		Fe(() => {
			Cf && window.clearTimeout(x);
		});
		let ee = X(() => {
			let n = [], o = {
				icon: r.value && !e.verticalArrows ? e.nextIcon : e.prevIcon,
				class: `v-window__${d.value ? "right" : "left"}`,
				onClick: a.prev,
				"aria-label": i("$vuetify.carousel.prev")
			};
			n.push(_.value ? t.prev ? t.prev({ props: o }) : K(ob, o, null) : G("div", null, null));
			let s = {
				icon: r.value && !e.verticalArrows ? e.prevIcon : e.nextIcon,
				class: `v-window__${d.value ? "left" : "right"}`,
				onClick: a.next,
				"aria-label": i("$vuetify.carousel.next")
			};
			return n.push(v.value ? t.next ? t.next({ props: s }) : K(ob, s, null) : G("div", null, null)), n;
		}), te = X(() => e.touch === !1 ? e.touch : {
			left: () => {
				d.value ? y() : b();
			},
			right: () => {
				d.value ? b() : y();
			},
			start: ({ originalEvent: e }) => {
				e.stopPropagation();
			},
			...e.touch === !0 ? {} : e.touch
		});
		function ne(t) {
			let [n, i] = r.value ? ["ArrowRight", "ArrowLeft"] : ["ArrowLeft", "ArrowRight"];
			(e.direction === "horizontal" && t.key === n || e.direction === "vertical" && t.key === "ArrowUp") && (t.preventDefault(), y(), Zn(() => {
				_.value ? O(0) : O(1);
			})), (e.direction === "horizontal" && t.key === i || e.direction === "vertical" && t.key === "ArrowDown") && (t.preventDefault(), b(), Zn(() => {
				v.value ? O(1) : O(0);
			}));
		}
		function O(e) {
			let t = ee.value[e];
			t && (Array.isArray(t) ? t[0] : t).el?.focus();
		}
		return uh(() => _r(K(e.tag, {
			ref: u,
			class: j([
				"v-window",
				{
					"v-window--show-arrows-on-hover": e.showArrows === "hover",
					"v-window--vertical-arrows": !!e.verticalArrows,
					"v-window--crossfade": !!e.crossfade
				},
				n.value,
				e.class
			]),
			style: A(e.style),
			onWheel: D
		}, { default: () => [G("div", {
			class: "v-window__container",
			style: { height: h.value }
		}, [t.default?.({ group: a }), e.showArrows !== !1 && G("div", {
			class: j([
				"v-window__controls",
				{ "v-window__controls--left": e.verticalArrows === "left" || e.verticalArrows === !0 },
				{ "v-window__controls--right": e.verticalArrows === "right" }
			]),
			onKeydown: ne
		}, [ee.value])]), t.additional?.({ group: a })] }), [[Tw, te.value]])), { group: a };
	}
}), Aw = Q({
	reverseTransition: {
		type: [Boolean, String],
		default: void 0
	},
	transition: {
		type: [Boolean, String],
		default: void 0
	},
	...Fm(),
	...Zv(),
	...GS()
}, "VWindowItem"), jw = $()({
	name: "VWindowItem",
	directives: { vTouch: Tw },
	props: Aw(),
	emits: { "group:selected": (e) => !0 },
	setup(e, { slots: t }) {
		let n = br(Ew), r = Qv(e, Dw), { isBooted: i } = Fv();
		if (!n || !r) throw Error("[Vuetify] VWindowItem must be used inside VWindow");
		let a = /* @__PURE__ */ P(!1), o = X(() => i.value && (n.isReversed.value ? e.reverseTransition !== !1 : e.transition !== !1));
		function s() {
			a.value && n && (a.value = !1, n.transitionCount.value > 0 && (--n.transitionCount.value, n.transitionCount.value === 0 && (n.transitionHeight.value = void 0)));
		}
		function c() {
			!a.value && n && (a.value = !0, n.transitionCount.value === 0 && (n.transitionHeight.value = Z(n.rootRef.value?.clientHeight)), n.transitionCount.value += 1);
		}
		function l() {
			s();
		}
		function u(e) {
			a.value && Zn(() => {
				o.value && a.value && n && (n.transitionHeight.value = Z(e.clientHeight));
			});
		}
		let d = X(() => {
			let t = n.isReversed.value ? e.reverseTransition : e.transition;
			return o.value ? {
				name: /* @__PURE__ */ Bu(t) ? t : n.transition.value,
				onBeforeEnter: c,
				onAfterEnter: s,
				onEnterCancelled: l,
				onBeforeLeave: c,
				onAfterLeave: s,
				onLeaveCancelled: l,
				onEnter: u
			} : !1;
		}), { hasContent: f } = KS(e, r.isSelected);
		return uh(() => K(_v, {
			transition: d.value,
			disabled: !i.value
		}, { default: () => [_r(G("div", {
			class: j([
				"v-window-item",
				r.selectedClass.value,
				e.class
			]),
			style: A([{ transitionDuration: n.transitionDuration.value }, e.style])
		}, [f.value && t.default?.()]), [[Hc, r.isSelected.value]])] })), { groupItem: r };
	}
}), Mw = Symbol.for("vuetify:v-slider");
function Nw(e, t, n) {
	let r = n === "vertical", i = t.getBoundingClientRect(), a = "touches" in e ? e.touches[0] : e;
	return r ? a.clientY - (i.top + i.height / 2) : a.clientX - (i.left + i.width / 2);
}
function Pw(e, t) {
	return "touches" in e && e.touches.length ? e.touches[0][t] : "changedTouches" in e && e.changedTouches.length ? e.changedTouches[0][t] : e[t];
}
var Fw = Q({
	disabled: {
		type: Boolean,
		default: null
	},
	error: Boolean,
	readonly: {
		type: Boolean,
		default: null
	},
	max: {
		type: [Number, String],
		default: 100
	},
	min: {
		type: [Number, String],
		default: 0
	},
	step: {
		type: [Number, String],
		default: 0
	},
	thumbColor: String,
	thumbLabel: {
		type: [Boolean, String],
		default: void 0,
		validator: (e) => /* @__PURE__ */ Hu(e) || e === "always" || e === "hover"
	},
	thumbGap: [Number, String],
	thumbSize: [Number, String],
	showTicks: {
		type: [Boolean, String],
		default: !1,
		validator: (e) => /* @__PURE__ */ Hu(e) || e === "always"
	},
	ticks: { type: [Array, Object] },
	tickSize: {
		type: [Number, String],
		default: 2
	},
	color: String,
	trackColor: String,
	trackFillColor: String,
	trackSize: [Number, String],
	direction: {
		type: String,
		default: "horizontal",
		validator: (e) => ["vertical", "horizontal"].includes(e)
	},
	reverse: Boolean,
	noKeyboard: Boolean,
	size: {
		type: String,
		default: "x-small",
		validator: (e) => [
			"x-small",
			"small",
			"medium",
			"large",
			"x-large"
		].includes(e)
	},
	variant: {
		type: String,
		default: "default",
		validator: (e) => ["default", "pill"].includes(e)
	},
	valueFormat: [String, Function],
	...mv(),
	...Tv({ elevation: 1 }),
	ripple: {
		type: Boolean,
		default: !0
	}
}, "Slider"), Iw = (e) => {
	let t = X(() => parseFloat(e.min)), n = X(() => parseFloat(e.max)), r = X(() => Number(e.step) > 0 ? parseFloat(e.step) : 0), i = X(() => Math.max(Zf(r.value), Zf(t.value)));
	function a(e) {
		if (e = parseFloat(e), r.value <= 0) return e;
		let a = Yf(e, t.value, n.value), o = t.value % r.value, s = Math.round((a - o) / r.value) * r.value + o;
		return a > s && s + r.value > n.value && (s = n.value), parseFloat(Math.min(s, n.value).toFixed(i.value));
	}
	return {
		min: t,
		max: n,
		step: r,
		decimals: i,
		roundValue: a
	};
}, Lw = ({ props: e, steps: t, onSliderStart: n, onSliderMove: r, onSliderEnd: i, getActiveThumb: a }) => {
	let o = zb(e), { isRtl: s } = Hh(), c = /* @__PURE__ */ L(() => !!e.reverse), l = X(() => e.direction === "vertical"), u = X(() => l.value !== c.value), { min: d, max: f, step: p, decimals: m, roundValue: h } = t, g = /* @__PURE__ */ L(() => e.thumbSize), _ = X(() => parseInt(e.tickSize, 10)), v = /* @__PURE__ */ L(() => e.trackSize), y = X(() => (f.value - d.value) / p.value), b = X(() => e.error || o.isDisabled.value ? void 0 : e.thumbColor ?? e.color), x = X(() => e.error || o.isDisabled.value ? void 0 : e.thumbColor), S = X(() => e.error || o.isDisabled.value ? void 0 : e.trackColor ?? e.color), C = X(() => e.error || o.isDisabled.value ? void 0 : e.trackFillColor ?? e.color), w = /* @__PURE__ */ P(!1), T = /* @__PURE__ */ P(!1);
	function E(e) {
		return e && (w.value || T.value) ? "active" : "idle";
	}
	let D = /* @__PURE__ */ P(0), ee = /* @__PURE__ */ N(), te = /* @__PURE__ */ N();
	function ne(t) {
		let n = ee.value?.$el;
		if (!n) return;
		let r = e.direction === "vertical", i = r ? "top" : "left", a = r ? "height" : "width", o = r ? "clientY" : "clientX", { [i]: c, [a]: l } = n.getBoundingClientRect(), p = Yf((Pw(t, o) - c - D.value) / l) || 0;
		return (r ? u.value : u.value !== s.value) && (p = 1 - p), h(d.value + p * (f.value - d.value));
	}
	let O = (e) => {
		let t = ne(e);
		t != null && i({ value: t }), w.value = !1, D.value = 0;
	}, re = (t) => {
		let i = ne(t);
		te.value = a(t), te.value && (w.value = !0, T.value = !1, te.value.contains(t.target) ? D.value = Nw(t, te.value, e.direction) : (D.value = 0, i != null && r({ value: i })), i != null && n({ value: i }), Zn(() => te.value?.focus()));
	}, k = {
		passive: !0,
		capture: !0
	};
	function ie(e) {
		let t = ne(e);
		t != null && r({ value: t });
	}
	function ae(e) {
		e.stopPropagation(), e.preventDefault(), O(e), window.removeEventListener("mousemove", ie, k), window.removeEventListener("mouseup", ae);
	}
	function oe(e) {
		O(e), window.removeEventListener("touchmove", ie, k), e.target?.removeEventListener("touchend", oe);
	}
	function se(e) {
		re(e), window.addEventListener("touchmove", ie, k), e.target?.addEventListener("touchend", oe, { passive: !1 });
	}
	function ce(e) {
		e.button === 0 && (e.preventDefault(), re(e), window.addEventListener("mousemove", ie, k), window.addEventListener("mouseup", ae, { passive: !1 }));
	}
	Fe(() => {
		Cf && (window.removeEventListener("touchmove", ie), window.removeEventListener("mousemove", ie), window.removeEventListener("mouseup", ae));
	});
	let le = (e) => {
		let t = (e - d.value) / (f.value - d.value) * 100;
		return Yf(isNaN(t) ? 0 : t, 0, 100);
	};
	function ue(t) {
		return e.valueFormat ? Xf(e.valueFormat, t, f.value, le(t)) : void 0;
	}
	let de = /* @__PURE__ */ L(() => e.showTicks), fe = X(() => de.value ? e.ticks ? Array.isArray(e.ticks) ? e.ticks.map((e) => ({
		value: e,
		position: le(e),
		label: e.toString()
	})) : Object.keys(e.ticks).map((t) => ({
		value: parseFloat(t),
		position: le(parseFloat(t)),
		label: e.ticks[t]
	})) : y.value === Infinity ? [] : (/* @__PURE__ */ rd(y.value + 1)).map((e) => {
		let t = d.value + e * p.value;
		return {
			value: t,
			position: le(t)
		};
	}) : []), pe = X(() => fe.value.some(({ label: e }) => !!e)), A = {
		activeThumbRef: te,
		color: /* @__PURE__ */ L(() => e.color),
		decimals: m,
		disabled: o.isDisabled,
		direction: /* @__PURE__ */ L(() => e.direction),
		elevation: /* @__PURE__ */ L(() => e.elevation),
		focusVisible: T,
		getValueText: ue,
		getThumbState: E,
		hasLabels: pe,
		isReversed: c,
		indexFromEnd: u,
		min: d,
		max: f,
		mousePressed: w,
		noKeyboard: /* @__PURE__ */ L(() => e.noKeyboard),
		numTicks: y,
		onSliderMousedown: ce,
		onSliderTouchstart: se,
		parsedTicks: fe,
		parseMouseMove: ne,
		position: le,
		readonly: o.isReadonly,
		rounded: /* @__PURE__ */ L(() => e.rounded),
		roundValue: h,
		showTicks: de,
		startOffset: D,
		step: p,
		thumbSize: g,
		thumbColor: b,
		thumbLabelColor: x,
		thumbLabel: /* @__PURE__ */ L(() => e.thumbLabel),
		ticks: /* @__PURE__ */ L(() => e.ticks),
		tickSize: _,
		trackColor: S,
		trackContainerRef: ee,
		trackFillColor: C,
		trackSize: v,
		variant: /* @__PURE__ */ L(() => e.variant),
		vertical: l
	};
	return yr(Mw, A), A;
}, Rw = Q({
	focused: Boolean,
	max: {
		type: Number,
		required: !0
	},
	min: {
		type: Number,
		required: !0
	},
	modelValue: {
		type: Number,
		required: !0
	},
	position: {
		type: Number,
		required: !0
	},
	ripple: {
		type: [Boolean, Object],
		default: !0
	},
	name: String,
	noKeyboard: Boolean,
	...Fm()
}, "VSliderThumb"), zw = $()({
	name: "VSliderThumb",
	directives: { vRipple: ib },
	props: Rw(),
	emits: { "update:modelValue": (e) => !0 },
	setup(e, { slots: t, emit: n }) {
		let r = br(Mw), { isRtl: i, rtlClasses: a } = Hh();
		if (!r) throw Error("[Vuetify] v-slider-thumb must be used inside v-slider or v-range-slider");
		let { min: o, max: s, thumbColor: c, thumbLabelColor: l, step: u, disabled: d, thumbSize: f, thumbLabel: p, direction: m, isReversed: h, vertical: g, readonly: _, elevation: v, mousePressed: y, focusVisible: b, decimals: x, indexFromEnd: S, getValueText: C } = r, w = /* @__PURE__ */ P(!1), T = /* @__PURE__ */ P(!1), { elevationClasses: E } = Ev(X(() => d.value ? void 0 : v.value)), { textColorClasses: D, textColorStyles: ee } = ov(c), { backgroundColorClasses: te, backgroundColorStyles: ne } = sv(l), { pageup: O, pagedown: re, end: k, home: ie, left: ae, right: oe, down: se, up: ce } = Lf, le = [
			O,
			re,
			k,
			ie,
			ae,
			oe,
			se,
			ce
		], ue = X(() => u.value ? [
			1,
			2,
			3
		] : [
			1,
			5,
			10
		]);
		function de(t, n) {
			if (e.noKeyboard || d.value || !le.includes(t.key)) return;
			t.preventDefault();
			let r = u.value || .1, a = (s.value - o.value) / r;
			if ([
				ae,
				oe,
				se,
				ce
			].includes(t.key)) {
				let e = (g.value ? [i.value ? ae : oe, h.value ? se : ce] : S.value === i.value ? [oe, ce] : [ae, ce]).includes(t.key) ? 1 : -1, o = t.shiftKey ? 2 : +!!t.ctrlKey;
				e === -1 && n === s.value && !o && !Number.isInteger(a) ? n -= a % 1 * r : n += e * r * ue.value[o];
			} else if (t.key === ie) n = o.value;
			else if (t.key === k) n = s.value;
			else {
				let e = t.key === re ? 1 : -1;
				n -= e * r * (a > 100 ? a / 10 : 10);
			}
			return Math.max(e.min, Math.min(e.max, n));
		}
		function fe(t) {
			let r = de(t, e.modelValue);
			b.value = !0, r != null && (T.value = !1, n("update:modelValue", r));
		}
		return z(() => e.focused, (e) => {
			e && (b.value = !y.value, T.value = !1);
		}), uh(() => {
			let n = Z(S.value ? 100 - e.position : e.position, "%"), r = C(e.modelValue), i = p.value === "always" || p.value === !0 && e.focused || p.value === "hover" && (w.value || e.focused && !T.value);
			return G("div", {
				class: j([
					"v-slider-thumb",
					{
						"v-slider-thumb--focused": e.focused,
						"v-slider-thumb--focus-visible": e.focused && b.value,
						"v-slider-thumb--pressed": e.focused && y.value
					},
					e.class,
					a.value
				]),
				style: A([{
					"--v-slider-thumb-position": n,
					"--v-slider-thumb-size": Z(f.value)
				}, e.style]),
				role: "slider",
				tabindex: d.value ? -1 : 0,
				"aria-label": e.name,
				"aria-valuemin": o.value,
				"aria-valuemax": s.value,
				"aria-valuenow": e.modelValue,
				"aria-valuetext": r,
				"aria-readonly": !!_.value,
				"aria-orientation": m.value,
				onKeydown: _.value ? void 0 : fe,
				onMouseenter: () => {
					w.value = !0;
				},
				onMouseleave: () => {
					w.value = !1, T.value = !0;
				}
			}, [
				G("div", {
					class: j([
						"v-slider-thumb__surface",
						D.value,
						E.value
					]),
					style: A(ee.value)
				}, null),
				_r(G("div", {
					class: j(["v-slider-thumb__ripple", D.value]),
					style: A(ee.value)
				}, null), [[
					ib,
					e.ripple,
					null,
					{
						circle: !0,
						center: !0
					}
				]]),
				K(J_, { origin: "bottom center" }, { default: () => [_r(G("div", { class: "v-slider-thumb__label-container" }, [G("div", {
					class: j(["v-slider-thumb__label", te.value]),
					style: A(ne.value)
				}, [G("div", null, [t["thumb-label"]?.({ modelValue: e.modelValue }) ?? r ?? e.modelValue.toFixed(u.value ? x.value : 1)]), G("div", { class: "v-slider-thumb__label-wedge" }, null)])]), [[Hc, i]])] })
			]);
		}), {};
	}
}), Bw = Q({
	start: {
		type: Number,
		required: !0
	},
	stop: {
		type: Number,
		required: !0
	},
	startThumb: String,
	stopThumb: String,
	...Fm()
}, "VSliderTrack"), Vw = $()({
	name: "VSliderTrack",
	props: Bw(),
	emits: {},
	setup(e, { slots: t }) {
		let n = br(Mw);
		if (!n) throw Error("[Vuetify] v-slider-track must be inside v-slider or v-range-slider");
		let { color: r, parsedTicks: i, rounded: a, isReversed: o, showTicks: s, tickSize: c, trackColor: l, trackFillColor: u, variant: d, vertical: f, min: p, max: m } = n, h = /* @__PURE__ */ L(() => d.value === "pill"), g = /* @__PURE__ */ L(() => o.value ? 100 - e.stop : e.start), _ = /* @__PURE__ */ L(() => o.value ? 100 - e.start : e.stop), v = /* @__PURE__ */ L(() => o.value ? e.stopThumb : e.startThumb), y = /* @__PURE__ */ L(() => o.value ? e.startThumb : e.stopThumb);
		function b(e, t) {
			return e ? e === "active" ? "var(--v-slider-pill-active-clearance)" : "var(--v-slider-pill-idle-clearance)" : t > 0 && t < 100 ? "var(--v-slider-pill-center-clearance)" : "0px";
		}
		let x = /* @__PURE__ */ N(), S = lf(/* @__PURE__ */ L(() => h.value ? x.value : void 0)), C = /* @__PURE__ */ L(() => (f.value ? S.height : S.width).value), { roundedClasses: w, roundedStyles: T } = hv(a), { backgroundColorClasses: E, backgroundColorStyles: D } = sv(u), { backgroundColorClasses: ee, backgroundColorStyles: te } = sv(l), { textColorClasses: ne, textColorStyles: O } = ov(() => h.value ? u.value : void 0), re = X(() => s.value ? (f.value ? i.value.slice().reverse() : i.value).map((n, r) => {
			let i = n.value !== p.value && n.value !== m.value ? Z(o.value ? 100 - n.position : n.position, "%") : void 0;
			return G("div", {
				key: n.value,
				class: j(["v-slider-track__tick", {
					"v-slider-track__tick--filled": n.position >= e.start && n.position <= e.stop,
					"v-slider-track__tick--first": n.value === (o.value ? m.value : p.value),
					"v-slider-track__tick--last": n.value === (o.value ? p.value : m.value)
				}]),
				style: { "--v-slider-tick-position": i }
			}, [(n.label || t["tick-label"]) && G("div", { class: "v-slider-track__tick-label" }, [t["tick-label"]?.({
				tick: n,
				index: r
			}) ?? n.label])]);
		}) : []);
		function k(e) {
			return G("div", {
				class: j([
					"v-slider-track__background",
					e && `v-slider-track__background--${e}`,
					ee.value,
					{ "v-slider-track__background--opacity": !!r.value || !u.value }
				]),
				style: A(te.value)
			}, null);
		}
		return uh(() => {
			let t = G("div", {
				class: j([
					"v-slider-track__fill",
					{
						"v-slider-track__fill--start": h.value && !v.value && g.value === 0,
						"v-slider-track__fill--end": h.value && !y.value && _.value === 100
					},
					E.value
				]),
				style: A(D.value)
			}, null);
			return G("div", {
				ref: x,
				class: j([
					"v-slider-track",
					w.value,
					e.class
				]),
				style: A([
					{
						"--v-slider-tick-size": Z(c.value),
						"--v-slider-value-start": Z(g.value, "%"),
						"--v-slider-value-stop": Z(_.value, "%")
					},
					h.value && {
						"--v-slider-track-length": Z(C.value),
						"--v-slider-value-start-offset": Z(g.value / 100 * C.value),
						"--v-slider-value-stop-offset": Z(_.value / 100 * C.value),
						"--v-slider-pill-start-gap": b(v.value, g.value),
						"--v-slider-pill-stop-gap": b(y.value, _.value)
					},
					T.value,
					e.style
				])
			}, [
				h.value ? G(V, null, [g.value > 0 && k("before"), _.value < 100 && k("after")]) : k(),
				t,
				h.value && g.value > 0 && G("div", {
					key: "stop-start",
					class: j([
						"v-slider-track__stop",
						"v-slider-track__stop--start",
						ne.value
					]),
					style: A(O.value)
				}, null),
				h.value && _.value < 100 && G("div", {
					key: "stop-end",
					class: j([
						"v-slider-track__stop",
						"v-slider-track__stop--end",
						ne.value
					]),
					style: A(O.value)
				}, null),
				s.value && G("div", {
					class: j([
						"v-slider-track__ticks",
						{ "v-slider-track__ticks--always-show": s.value === "always" },
						ne.value
					]),
					style: A(O.value)
				}, [re.value])
			]);
		}), {};
	}
}), Hw = Q({
	...Ib(),
	...Fw(),
	...Hb(),
	appendInnerIcon: fh,
	centered: Boolean,
	prependInnerIcon: fh,
	modelValue: {
		type: [Number, String],
		default: 0
	}
}, "VSlider"), Uw = $()({
	name: "VSlider",
	inheritAttrs: !1,
	props: Hw(),
	emits: {
		"update:focused": (e) => !0,
		"update:modelValue": (e) => !0,
		start: (e) => !0,
		end: (e) => !0
	},
	setup(e, { slots: t, emit: n, attrs: r }) {
		let i = /* @__PURE__ */ N(), a = /* @__PURE__ */ N(), o = /* @__PURE__ */ N(), s = /* @__PURE__ */ N(), c = /* @__PURE__ */ N(), { rtlClasses: l } = Hh(), u = Iw(e), d = wh(e, "modelValue", void 0, (e) => u.roundValue(e ?? u.min.value)), { min: f, max: p, mousePressed: m, roundValue: h, onSliderMousedown: g, onSliderTouchstart: _, trackContainerRef: v, position: y, hasLabels: b, disabled: x, readonly: S, noKeyboard: C, isReversed: w, trackFillColor: T, trackSize: E, vertical: D, getThumbState: ee } = Lw({
			props: e,
			steps: u,
			onSliderStart: () => {
				!x.value && !S.value && n("start", d.value);
			},
			onSliderEnd: ({ value: e }) => {
				let t = h(e);
				!x.value && !S.value && (d.value = t), n("end", t);
			},
			onSliderMove: ({ value: e }) => {
				!x.value && !S.value && (d.value = h(e));
			},
			getActiveThumb: () => i.value?.$el
		}), { isFocused: te, focus: ne, blur: O } = Lb(e), re = X(() => y(d.value)), k = /* @__PURE__ */ L(() => w.value ? 100 - re.value : re.value), ie = /* @__PURE__ */ L(() => e.centered ? 50 : 0), ae = /* @__PURE__ */ L(() => e.variant === "pill"), oe = /* @__PURE__ */ L(() => ae.value && !!(e.prependInnerIcon || t["prepend-inner"])), se = /* @__PURE__ */ L(() => ae.value && !!(e.appendInnerIcon || t["append-inner"])), ce = /* @__PURE__ */ L(() => oe.value || se.value), le = lf(/* @__PURE__ */ L(() => ce.value ? a.value : void 0)), ue = lf(o), de = lf(s);
		function fe(e) {
			return (D.value ? e.height : e.width).value;
		}
		let { textColorClasses: pe, textColorStyles: me } = ov(T);
		function he(n) {
			let r = n === "prepend", i = (r ? k.value : 100 - k.value) / 100 * fe(le) < fe(r ? ue : de), a = !e.centered && r !== w.value;
			return G("div", {
				key: `${n}-inner`,
				ref: r ? o : s,
				class: j([
					"v-slider__inner-icon",
					`v-slider__inner-icon--${n}`,
					{
						"v-slider__inner-icon--flipped": i,
						"v-slider__inner-icon--filled": a !== i
					},
					pe.value
				]),
				style: A(me.value)
			}, [t[`${n}-inner`]?.() ?? K(sy, { icon: r ? e.prependInnerIcon : e.appendInnerIcon }, null)]);
		}
		return uh(() => {
			let n = Ub.filterProps(e), [o, s] = Kf(r), u = !!(e.label || t.label || t.prepend), h = re.value < ie.value, y = ee(te.value);
			return K(Ub, Y({
				ref: c,
				class: [
					"v-slider",
					{
						"v-slider--has-labels": !!t["tick-label"] || b.value,
						"v-slider--focused": te.value,
						"v-slider--pressed": m.value,
						"v-slider--disabled": x.value,
						[`v-slider--variant-${e.variant}`]: e.variant !== "default",
						[`v-slider--size-${e.size}`]: ae.value,
						"v-slider--has-prepend-inner": oe.value,
						"v-slider--has-append-inner": se.value
					},
					l.value,
					e.class
				],
				style: e.style
			}, n, o, { focused: te.value }), {
				...t,
				prepend: u ? (n) => G(V, null, [t.label?.(n) ?? (e.label ? K(xb, {
					id: n.id.value,
					class: "v-slider__label",
					text: e.label
				}, null) : void 0), t.prepend?.(n)]) : void 0,
				default: ({ id: n, messagesId: r }) => G("div", {
					ref: a,
					class: "v-slider__container",
					style: {
						"--v-slider-track-size": Z(E.value),
						"--v-slider-thumb-gap": Z(e.thumbGap),
						"--v-slider-inner-icon-position": ce.value ? Z(k.value, "%") : void 0
					},
					onMousedown: S.value ? void 0 : g,
					onTouchstartPassive: S.value ? void 0 : _
				}, [
					G("input", {
						id: n.value,
						name: e.name || n.value,
						disabled: x.value,
						readonly: S.value,
						tabindex: "-1",
						value: d.value
					}, null),
					K(Vw, {
						ref: v,
						start: Math.min(re.value, ie.value),
						stop: Math.max(re.value, ie.value),
						startThumb: h ? y : void 0,
						stopThumb: h ? void 0 : y
					}, { "tick-label": t["tick-label"] }),
					oe.value && he("prepend"),
					se.value && he("append"),
					K(zw, Y({
						ref: i,
						"aria-describedby": r.value,
						focused: te.value,
						noKeyboard: C.value,
						min: f.value,
						max: p.value,
						modelValue: d.value,
						"onUpdate:modelValue": (e) => d.value = e,
						position: re.value,
						elevation: e.elevation,
						onFocus: ne,
						onBlur: O,
						ripple: e.ripple,
						name: e.name
					}, s), { "thumb-label": t["thumb-label"] })
				])
			});
		}), Ab({ focus: () => i.value?.$el.focus() }, c);
	}
}), Ww = Q({
	expandOnClick: Boolean,
	showExpand: Boolean,
	expanded: {
		type: Array,
		default: () => []
	},
	expandStrategy: {
		type: String,
		default: "multiple"
	}
}, "DataTable-expand"), Gw = Symbol.for("vuetify:datatable:expanded");
function Kw(e) {
	let t = /* @__PURE__ */ L(() => e.expandOnClick), n = wh(e, "expanded", e.expanded, (e) => new Set(e), (e) => [...e.values()]);
	function r(t, r) {
		let i = /* @__PURE__ */ sn(t.value), a = r && e.expandStrategy === "single" ? /* @__PURE__ */ new Set() : new Set(n.value);
		if (r) a.add(t.value);
		else {
			let e = [...n.value].find((e) => /* @__PURE__ */ sn(e) === i);
			a.delete(e);
		}
		n.value = a;
	}
	function i(e) {
		let t = /* @__PURE__ */ sn(e.value);
		return [...n.value].some((e) => /* @__PURE__ */ sn(e) === t);
	}
	function a(e) {
		r(e, !i(e));
	}
	let o = {
		expand: r,
		expanded: n,
		expandOnClick: t,
		isExpanded: i,
		toggleExpand: a
	};
	return yr(Gw, o), o;
}
function qw() {
	let e = br(Gw);
	if (!e) throw Error("foo");
	return e;
}
// node_modules/vuetify/lib/components/VDataTable/composables/group.js
var Jw = Q({
	groupBy: {
		type: Array,
		default: () => []
	},
	opened: {
		type: Array,
		default: () => []
	},
	openAll: Boolean,
	groupKey: Function
}, "DataTable-group"), Yw = Symbol.for("vuetify:data-table-group");
function Xw(e) {
	return {
		groupBy: wh(e, "groupBy"),
		opened: wh(e, "opened"),
		openAll: /* @__PURE__ */ L(() => e.openAll),
		groupKey: /* @__PURE__ */ L(() => e.groupKey)
	};
}
function Zw(e) {
	let { disableSort: t, groupBy: n, sortBy: r } = e, i = e.opened ?? /* @__PURE__ */ N([]), a = /* @__PURE__ */ P(new Set(i.value));
	z(i, (e) => {
		a.value = new Set(e);
	});
	let o = X({
		get: () => a.value,
		set: (e) => {
			a.value = e, i.value = [...e.values()];
		}
	}), s = X(() => n.value.map((e) => ({
		...e,
		order: e.order ?? !1
	})).concat(t?.value ? [] : r.value));
	function c(e) {
		return o.value.has(e.id);
	}
	function l(e) {
		let t = new Set(o.value);
		c(e) ? t.delete(e.id) : t.add(e.id), o.value = t;
	}
	function u(e) {
		function t(e) {
			let n = [];
			for (let r of e.items) "type" in r && r.type === "group" ? n.push(...t(r)) : n.push(r);
			return [...new Set(n)];
		}
		return t({
			type: "group",
			items: e,
			id: "dummy",
			key: "dummy",
			value: "dummy",
			depth: 0
		});
	}
	let d = {
		sortByWithGroups: s,
		toggleGroup: l,
		opened: o,
		groupBy: n,
		extractRows: u,
		isGroupOpen: c
	};
	return yr(Yw, d), d;
}
function Qw() {
	let e = br(Yw);
	if (!e) throw Error("Missing group!");
	return e;
}
function $w(e, t) {
	if (!e.length) return [];
	let n = /* @__PURE__ */ new Map();
	for (let r of e) {
		let e = jf(r.raw, t);
		n.has(e) || n.set(e, []), n.get(e).push(r);
	}
	return n;
}
var eT = (e, t, n) => `${n}_${e}_${t}`;
function tT(e, t, n, r = 0, i = "root") {
	if (!t.length) return [];
	let a = $w(e, t[0]), o = [], s = t.slice(1);
	return a.forEach((e, a) => {
		let c = t[0], l = n ? n({
			key: c,
			value: a,
			parentKey: r === 0 ? null : i
		}) : eT(c, a, i);
		o.push({
			depth: r,
			id: l,
			key: c,
			value: a,
			items: s.length ? tT(e, s, n, r + 1, l) : e,
			type: "group"
		});
	}), o;
}
function nT(e) {
	return e.flatMap((e) => [e.id, ...nT(e.items.filter((e) => "type" in e && e.type === "group"))]);
}
function rT(e, t, n, r, i) {
	z(X(() => !I(t) || !r.value.length ? /* @__PURE__ */ new Set() : new Set(nT(tT(I(n), r.value.map((e) => e.key), I(i))))), (n, r) => {
		if (!I(t)) return;
		let i = new Set(e.value), a = !1;
		for (let e of n) !r?.has(e) && !i.has(e) && (i.add(e), a = !0);
		for (let e of r ?? []) !n.has(e) && i.has(e) && (i.delete(e), a = !0);
		a && (e.value = i);
	}, { immediate: !0 });
}
function iT(e, t, n) {
	let r = [];
	for (let i of e) "type" in i && i.type === "group" ? (i.value != null && r.push(i), (t(i) || i.value == null) && (r.push(...iT(i.items, t, n)), n && r.push({
		...i,
		type: "group-summary"
	}))) : r.push(i);
	return r;
}
function aT(e, t, n, r, i, a) {
	let o = X(() => t.value.length ? tT(I(e), t.value.map((e) => e.key), I(a)) : []), s = i ?? ((e) => n.value.has(e.id));
	return {
		groups: o,
		flatItems: X(() => t.value.length ? iT(o.value, s, I(r)) : I(e))
	};
}
// node_modules/vuetify/lib/components/VDataTable/composables/options.js
function oT({ page: e, itemsPerPage: t, sortBy: n, groupBy: r, search: i }) {
	let a = Im("VDataTable"), o = () => ({
		page: e.value,
		itemsPerPage: t.value,
		sortBy: n.value,
		groupBy: r.value,
		search: i.value
	}), s = null;
	z(o, (t) => {
		Qm(s, t) || (s && s.search !== t.search && (e.value = 1, t.page = 1), a.emit("update:options", t), s = t);
	}, {
		deep: !0,
		immediate: !0
	});
}
// node_modules/vuetify/lib/components/VDataTable/composables/paginate.js
var sT = Q({
	page: {
		type: [Number, String],
		default: 1
	},
	itemsPerPage: {
		type: [Number, String],
		default: 10
	},
	pageBy: {
		type: String,
		default: "any"
	}
}, "DataTable-paginate"), cT = Symbol.for("vuetify:data-table-pagination");
function lT(e) {
	return {
		page: wh(e, "page", void 0, (e) => Number(e ?? 1)),
		itemsPerPage: wh(e, "itemsPerPage", void 0, (e) => Number(e ?? 10))
	};
}
function uT(e) {
	let { page: t, itemsPerPage: n, itemsLength: r } = e, i = X(() => n.value === -1 ? 0 : n.value * (t.value - 1)), a = X(() => n.value === -1 ? r.value : Math.min(r.value, i.value + n.value)), o = X(() => n.value === -1 || r.value === 0 ? 1 : Math.ceil(r.value / n.value));
	z([t, o], () => {
		t.value > o.value && (t.value = o.value);
	});
	function s(e) {
		n.value = e, t.value = 1;
	}
	function c() {
		t.value = Yf(t.value + 1, 1, o.value);
	}
	function l() {
		t.value = Yf(t.value - 1, 1, o.value);
	}
	function u(e) {
		t.value = Yf(e, 1, o.value);
	}
	let d = {
		page: t,
		itemsPerPage: n,
		startIndex: i,
		stopIndex: a,
		pageCount: o,
		itemsLength: r,
		nextPage: c,
		prevPage: l,
		setPage: u,
		setItemsPerPage: s
	};
	return yr(cT, d), d;
}
function dT() {
	let e = br(cT);
	if (!e) throw Error("Missing pagination!");
	return e;
}
function fT(e) {
	let t = Im("usePaginatedItems"), { items: n, startIndex: r, stopIndex: i, itemsPerPage: a } = e, o = X(() => a.value <= 0 ? I(n) : I(n).slice(r.value, i.value));
	return z(o, (e) => {
		t.emit("update:currentItems", e);
	}, { immediate: !0 }), { paginatedItems: o };
}
function pT(e) {
	let { sortedItems: t, paginate: n, group: r } = e, i = I(e.pageBy);
	if (i === "item") {
		let { paginatedItems: e, pageCount: i, setItemsPerPage: a, prevPage: o, nextPage: s, setPage: c } = n(t), { flatItems: l } = r(e);
		return {
			pageCount: i,
			setItemsPerPage: a,
			prevPage: o,
			nextPage: s,
			setPage: c,
			paginatedItems: l
		};
	}
	if (i === "group") {
		let { flatItems: e, groups: i } = r(t), { paginatedItems: a, pageCount: o, setItemsPerPage: s, prevPage: c, nextPage: l, setPage: u } = n(i);
		return {
			pageCount: o,
			setItemsPerPage: s,
			prevPage: c,
			nextPage: l,
			setPage: u,
			paginatedItems: X(() => {
				if (!a.value.length) return [];
				let t = a.value.at(0).id, n = a.value.at(-1).id, r = e.value.findIndex((e) => e.type === "group" && e.id === t), i = e.value.findIndex((e) => e.type === "group" && e.id === n), o = e.value.findIndex((e, t) => t > i && e.type === "group" && e.depth === 0);
				return e.value.slice(r, o === -1 ? void 0 : o);
			})
		};
	}
	if (i === "any") {
		let { flatItems: e } = r(t), { paginatedItems: i, pageCount: a, setItemsPerPage: o, prevPage: s, nextPage: c, setPage: l } = n(e);
		return {
			pageCount: a,
			setItemsPerPage: o,
			prevPage: s,
			nextPage: c,
			setPage: l,
			paginatedItems: i
		};
	}
	throw Error(`Unrecognized pagination target ${i}`);
}
// node_modules/vuetify/lib/components/VDataTable/composables/select.js
var mT = {
	showSelectAll: !1,
	allSelected: () => [],
	select: ({ items: e, value: t }) => new Set(t ? [e[0]?.value] : []),
	selectAll: ({ selected: e }) => e
}, hT = {
	showSelectAll: !0,
	allSelected: ({ currentPage: e }) => e,
	select: ({ items: e, value: t, selected: n }) => {
		for (let r of e) t ? n.add(r.value) : n.delete(r.value);
		return n;
	},
	selectAll: ({ value: e, currentPage: t, selected: n }) => hT.select({
		items: t,
		value: e,
		selected: n
	})
}, gT = {
	showSelectAll: !0,
	allSelected: ({ filteredItems: e }) => e,
	select: hT.select,
	selectAll: ({ value: e, filteredItems: t, selected: n }) => hT.select({
		items: t,
		value: e,
		selected: n
	})
}, _T = {
	showSelectAll: !0,
	allSelected: ({ allItems: e }) => e,
	select: ({ items: e, value: t, selected: n }) => {
		for (let r of e) t ? n.add(r.value) : n.delete(r.value);
		return n;
	},
	selectAll: ({ value: e, allItems: t }) => new Set(e ? t.map((e) => e.value) : [])
}, vT = Q({
	showSelect: Boolean,
	selectStrategy: {
		type: [String, Object],
		default: "page"
	},
	modelValue: {
		type: Array,
		default: () => []
	},
	valueComparator: Function
}, "DataTable-select"), yT = Symbol.for("vuetify:data-table-selection");
function bT(e, { allItems: t, filteredItems: n = t, currentPage: r }) {
	let i = wh(e, "modelValue", e.modelValue, (n) => {
		let r = e.valueComparator;
		return r ? new Set(qf(n).map((e) => t.value.find((t) => r(e, t.value))?.value ?? e)) : new Set(qf(n).map((e) => wp(e) ? t.value.find((t) => e === t.value)?.value ?? e : t.value.find((t) => Qm(e, t.value))?.value ?? e));
	}, (e) => [...e.values()]), a = X(() => t.value.filter((e) => e.selectable)), o = X(() => I(n).filter((e) => e.selectable)), s = X(() => I(r).filter((e) => e.selectable)), c = X(() => {
		if (/* @__PURE__ */ Uu(e.selectStrategy)) return e.selectStrategy;
		switch (e.selectStrategy) {
			case "single": return mT;
			case "filtered": return gT;
			case "all": return _T;
			default: return hT;
		}
	}), l = /* @__PURE__ */ P(null);
	function u(e) {
		return qf(e).every((e) => i.value.has(e.value));
	}
	function d(e) {
		return qf(e).some((e) => i.value.has(e.value));
	}
	function f(e, t) {
		let n = c.value.select({
			items: e,
			value: t,
			selected: new Set(i.value)
		});
		i.value = n;
	}
	function p(t, n, i) {
		let a = [], o = I(r);
		if (n ??= o.findIndex((e) => e.value === t.value), e.selectStrategy !== "single" && i?.shiftKey && l.value !== null) {
			let [e, t] = [l.value, n].sort((e, t) => e - t);
			a.push(...o.slice(e, t + 1).filter((e) => e.selectable));
		} else a.push(t), l.value = n;
		f(a, !u([t]));
	}
	function m(e) {
		let t = c.value.selectAll({
			value: e,
			allItems: a.value,
			filteredItems: o.value,
			currentPage: s.value,
			selected: new Set(i.value)
		});
		i.value = t;
	}
	let h = {
		toggleSelect: p,
		select: f,
		selectAll: m,
		isSelected: u,
		isSomeSelected: d,
		someSelected: X(() => i.value.size > 0),
		allSelected: X(() => {
			let e = c.value.allSelected({
				allItems: a.value,
				filteredItems: o.value,
				currentPage: s.value
			});
			return !!e.length && u(e);
		}),
		showSelectAll: /* @__PURE__ */ L(() => c.value.showSelectAll),
		lastSelectedIndex: l,
		selectStrategy: c
	};
	return yr(yT, h), h;
}
function xT() {
	let e = br(yT);
	if (!e) throw Error("Missing selection!");
	return e;
}
// node_modules/vuetify/lib/components/VDataTable/composables/sort.js
var ST = Q({
	initialSortOrder: {
		type: String,
		default: "asc",
		validator: (e) => !e || ["asc", "desc"].includes(e)
	},
	sortBy: {
		type: Array,
		default: () => []
	},
	customKeySort: Object,
	multiSort: {
		type: [Boolean, Object],
		default: !1
	},
	mustSort: Boolean
}, "DataTable-sort"), CT = Symbol.for("vuetify:data-table-sort");
function wT(e) {
	return {
		initialSortOrder: /* @__PURE__ */ L(() => e.initialSortOrder),
		sortBy: wh(e, "sortBy"),
		multiSort: /* @__PURE__ */ L(() => e.multiSort),
		mustSort: /* @__PURE__ */ L(() => e.mustSort)
	};
}
function TT(e, t) {
	if (!/* @__PURE__ */ Uu(e)) return { active: !!e };
	let { key: n, mode: r, modifier: i } = e, a = i === "alt" && t?.altKey || i === "shift" && t?.shiftKey;
	return {
		active: !n || t?.ctrlKey || t?.metaKey || !1,
		mode: a ? r === "append" ? "prepend" : "append" : r
	};
}
function ET(e) {
	let { initialSortOrder: t, sortBy: n, mustSort: r, multiSort: i, page: a } = e, o = (e, o, s = !1) => {
		if (e.key == null) return;
		let c = n.value.map((e) => ({ ...e })) ?? [], l = c.find((t) => t.key === e.key), u = t.value, d = t.value === "desc" ? "asc" : "desc";
		if (l) l.order === d ? s || r.value && c.length === 1 ? l.order = t.value : c = c.filter((t) => t.key !== e.key) : l.order = d;
		else {
			let { active: t, mode: n } = TT(i.value, o);
			t ? n === "prepend" ? c.unshift({
				key: e.key,
				order: u
			}) : c.push({
				key: e.key,
				order: u
			}) : c = [{
				key: e.key,
				order: u
			}];
		}
		n.value = c, a && (a.value = 1);
	};
	function s(e) {
		return !!n.value.find((t) => t.key === e.key);
	}
	let c = {
		sortBy: n,
		toggleSort: o,
		isSorted: s
	};
	return yr(CT, c), c;
}
function DT() {
	let e = br(CT);
	if (!e) throw Error("Missing sort!");
	return e;
}
function OT(e, t, n, r) {
	let i = zh();
	return { sortedItems: X(() => n.value.length ? kT(t.value, n.value, i.current.value, {
		transform: r?.transform,
		sortFunctions: {
			...e.customKeySort,
			...r?.sortFunctions?.value
		},
		sortRawFunctions: r?.sortRawFunctions?.value
	}) : t.value) };
}
function kT(e, t, n, r) {
	let i = new Intl.Collator(n, {
		sensitivity: "accent",
		usage: "sort"
	});
	return e.map((e) => [e, r?.transform ? r.transform(e) : e]).sort((e, n) => {
		for (let a = 0; a < t.length; a++) {
			let o = !1, s = t[a].key, c = t[a].order ?? "asc";
			if (c === !1) continue;
			let l = jf(e[1], s), u = jf(n[1], s), d = e[0].raw, f = n[0].raw;
			if (c === "desc" && ([l, u] = [u, l], [d, f] = [f, d]), r?.sortRawFunctions?.[s]) {
				let e = r.sortRawFunctions[s](d, f);
				if (e == null) continue;
				if (o = !0, e) return e;
			}
			if (r?.sortFunctions?.[s]) {
				let e = r.sortFunctions[s](l, u);
				if (e == null) continue;
				if (o = !0, e) return e;
			}
			if (!o && (l instanceof Date && u instanceof Date && (l = l.getTime(), u = u.getTime()), [l, u] = [l, u].map((e) => e == null ? e : e.toString().toLocaleLowerCase()), l !== u)) return gp(l) && gp(u) ? 0 : gp(l) ? -1 : gp(u) ? 1 : !isNaN(l) && !isNaN(u) ? Number(l) - Number(u) : i.compare(l, u);
		}
		return 0;
	}).map(([e]) => e);
}
// node_modules/vuetify/lib/composables/refs.js
function AT() {
	let e = /* @__PURE__ */ N([]);
	$i(() => e.value = []);
	function t(t, n) {
		e.value[n] = t;
	}
	return {
		refs: e,
		updateRef: t
	};
}
// node_modules/vuetify/lib/components/VPagination/VPagination.js
var jT = Q({
	activeColor: String,
	start: {
		type: [Number, String],
		default: 1
	},
	modelValue: {
		type: Number,
		default: (e) => e.start
	},
	disabled: Boolean,
	length: {
		type: [Number, String],
		default: 1,
		validator: (e) => e % 1 == 0
	},
	totalVisible: [Number, String],
	firstIcon: {
		type: fh,
		default: "$first"
	},
	prevIcon: {
		type: fh,
		default: "$prev"
	},
	nextIcon: {
		type: fh,
		default: "$next"
	},
	lastIcon: {
		type: fh,
		default: "$last"
	},
	ariaLabel: {
		type: String,
		default: "$vuetify.pagination.ariaLabel.root"
	},
	pageAriaLabel: {
		type: String,
		default: "$vuetify.pagination.ariaLabel.page"
	},
	currentPageAriaLabel: {
		type: String,
		default: "$vuetify.pagination.ariaLabel.currentPage"
	},
	firstAriaLabel: {
		type: String,
		default: "$vuetify.pagination.ariaLabel.first"
	},
	previousAriaLabel: {
		type: String,
		default: "$vuetify.pagination.ariaLabel.previous"
	},
	nextAriaLabel: {
		type: String,
		default: "$vuetify.pagination.ariaLabel.next"
	},
	lastAriaLabel: {
		type: String,
		default: "$vuetify.pagination.ariaLabel.last"
	},
	ellipsis: {
		type: String,
		default: "..."
	},
	showFirstLastPage: {
		type: [Boolean, String],
		default: !1
	},
	...Cv(),
	...Fm(),
	...zv(),
	...Tv(),
	...mv(),
	...Hv(),
	...F_({ tag: "nav" }),
	...a_(),
	...Kv({ variant: "text" })
}, "VPagination"), MT = $()({
	name: "VPagination",
	props: jT(),
	emits: {
		"update:modelValue": (e) => !0,
		first: (e) => !0,
		prev: (e) => !0,
		next: (e) => !0,
		last: (e) => !0
	},
	setup(e, { slots: t, emit: n }) {
		let r = wh(e, "modelValue"), { t: i, n: a } = zh(), { isRtl: o } = Hh(), { themeClasses: s } = __(e), { width: c } = Jg(), l = /* @__PURE__ */ P(-1);
		Um(void 0, { scoped: !0 });
		let u = /* @__PURE__ */ P();
		cf(u, () => {
			l.value = d() ?? l.value;
		});
		function d() {
			let e = u.value?.querySelector(".v-pagination__list"), t = Array.from(e?.children ?? []);
			if (!e || t.length < 2) return;
			let n = t.map((e) => e.getBoundingClientRect()), r = (Math.max(...n.map((e) => e.right)) - Math.min(...n.map((e) => e.left)) - n.reduce((e, t) => e + t.width, 0)) / (t.length - 1), i = 0, a = 0, o = 0;
			t.forEach((e, t) => {
				let s = n[t].width + r;
				e.classList.contains("v-pagination__item") ? (a += s, o++) : i += s;
			});
			let s = o ? a / o : n[0].width + r;
			return g(e.getBoundingClientRect().width - i, s);
		}
		let f = 0;
		cf(() => u.value?.parentElement, (e) => {
			let t = e[0]?.contentRect.width ?? 0, n = f > 0 && t > f;
			f = t, n && (l.value = -1);
		});
		let p = X(() => parseInt(e.length, 10)), m = X(() => parseInt(e.start, 10)), h = X(() => e.totalVisible == null ? l.value >= 0 ? l.value : g(c.value - 58 * (e.showFirstLastPage ? 4 : 2), 58) : parseInt(e.totalVisible, 10));
		function g(e, t) {
			return Math.max(0, Math.floor(Number((e / t).toFixed(2))));
		}
		function _(t) {
			if (t <= 0) return [];
			if (t === 1) return [r.value];
			if (p.value <= t) return /* @__PURE__ */ rd(p.value, m.value);
			let n = t % 2 == 0, i = n ? t / 2 : Math.floor(t / 2), a = n ? i : i + 1, o = p.value - i;
			if (a - r.value >= 0) return [
				.../* @__PURE__ */ rd(Math.max(1, t - 1), m.value),
				e.ellipsis,
				p.value
			];
			if (r.value - o >= +!!n) {
				let n = t - 1, r = p.value - n + m.value;
				return [
					m.value,
					e.ellipsis,
					.../* @__PURE__ */ rd(n, r)
				];
			}
			{
				let n = Math.max(1, t - 2), i = n === 1 ? r.value : r.value - Math.ceil(n / 2) + m.value;
				return [
					m.value,
					e.ellipsis,
					.../* @__PURE__ */ rd(n, i),
					e.ellipsis,
					p.value
				];
			}
		}
		let v = X(() => {
			if (p.value <= 0 || isNaN(p.value) || p.value > 2 ** 53 - 1) return [];
			if (e.totalVisible != null) return _(h.value);
			if (p.value < 3) return /* @__PURE__ */ rd(p.value, m.value);
			let t = h.value, n = t, r = _(n);
			for (; r.length > t;) r = _(--n);
			return r.map((e, t) => {
				if (!/* @__PURE__ */ Bu(e)) return e;
				let n = r[t - 1];
				return r[t + 1] === n + 2 ? n + 1 : e;
			});
		});
		z(v, () => {
			let e = d();
			e != null && e < h.value && (l.value = e);
		}, { flush: "post" });
		function y(e, t, i) {
			e.preventDefault(), r.value = t, i && n(i, t);
		}
		let { refs: b, updateRef: x } = AT();
		Um({ VPaginationBtn: {
			color: /* @__PURE__ */ L(() => e.color),
			border: /* @__PURE__ */ L(() => e.border),
			density: /* @__PURE__ */ L(() => e.density),
			size: /* @__PURE__ */ L(() => e.size),
			variant: /* @__PURE__ */ L(() => e.variant),
			rounded: /* @__PURE__ */ L(() => e.rounded),
			elevation: /* @__PURE__ */ L(() => e.elevation)
		} });
		let S = X(() => v.value.map((t, n) => {
			let o = (e) => x(e, n);
			if (/* @__PURE__ */ Bu(t)) return {
				isActive: !1,
				key: `ellipsis-${n}`,
				page: t,
				props: {
					ref: o,
					ellipsis: !0,
					icon: !0,
					disabled: !0
				}
			};
			{
				let n = t === r.value;
				return {
					isActive: n,
					key: t,
					page: a(t),
					props: {
						ref: o,
						ellipsis: !1,
						icon: !0,
						disabled: !!e.disabled || Number(e.length) < 2,
						color: n ? e.activeColor : e.color,
						"aria-current": n,
						"aria-label": i(n ? e.currentPageAriaLabel : e.pageAriaLabel, t),
						onClick: (e) => y(e, t)
					}
				};
			}
		})), C = X(() => {
			let t = !!e.disabled || r.value <= m.value, n = !!e.disabled || r.value >= m.value + p.value - 1;
			return {
				first: [!0, "only-first"].includes(e.showFirstLastPage) ? {
					icon: o.value ? e.lastIcon : e.firstIcon,
					onClick: (e) => y(e, m.value, "first"),
					disabled: t,
					"aria-label": i(e.firstAriaLabel),
					"aria-disabled": t
				} : void 0,
				prev: {
					icon: o.value ? e.nextIcon : e.prevIcon,
					onClick: (e) => y(e, r.value - 1, "prev"),
					disabled: t,
					"aria-label": i(e.previousAriaLabel),
					"aria-disabled": t
				},
				next: {
					icon: o.value ? e.prevIcon : e.nextIcon,
					onClick: (e) => y(e, r.value + 1, "next"),
					disabled: n,
					"aria-label": i(e.nextAriaLabel),
					"aria-disabled": n
				},
				last: e.showFirstLastPage === !0 ? {
					icon: o.value ? e.firstIcon : e.lastIcon,
					onClick: (e) => y(e, m.value + p.value - 1, "last"),
					disabled: n,
					"aria-label": i(e.lastAriaLabel),
					"aria-disabled": n
				} : void 0
			};
		});
		function w() {
			let e = r.value - m.value;
			b.value[e]?.$el.focus();
		}
		function T(t) {
			t.key === Lf.left && !e.disabled && r.value > Number(e.start) ? (--r.value, Zn(w)) : t.key === Lf.right && !e.disabled && r.value < m.value + p.value - 1 && (r.value += 1, Zn(w));
		}
		return uh(() => K(e.tag, {
			ref: u,
			class: j([
				"v-pagination",
				s.value,
				e.class
			]),
			style: A(e.style),
			role: "navigation",
			"aria-label": i(e.ariaLabel),
			onKeydown: T,
			"data-testid": "v-pagination-root"
		}, { default: () => [G("ul", { class: "v-pagination__list" }, [
			[!0, "only-first"].includes(e.showFirstLastPage) && G("li", {
				key: "first",
				class: "v-pagination__first",
				"data-testid": "v-pagination-first"
			}, [t.first ? t.first(C.value.first) : K(ob, Y({ _as: "VPaginationBtn" }, C.value.first), null)]),
			G("li", {
				key: "prev",
				class: "v-pagination__prev",
				"data-testid": "v-pagination-prev"
			}, [t.prev ? t.prev(C.value.prev) : K(ob, Y({ _as: "VPaginationBtn" }, C.value.prev), null)]),
			S.value.map((e, n) => G("li", {
				key: e.key,
				class: j(["v-pagination__item", { "v-pagination__item--is-active": e.isActive }]),
				"data-testid": "v-pagination-item"
			}, [t.item ? t.item(e) : K(ob, Y({ _as: "VPaginationBtn" }, e.props), { default: () => [e.page] })])),
			G("li", {
				key: "next",
				class: "v-pagination__next",
				"data-testid": "v-pagination-next"
			}, [t.next ? t.next(C.value.next) : K(ob, Y({ _as: "VPaginationBtn" }, C.value.next), null)]),
			e.showFirstLastPage === !0 && G("li", {
				key: "last",
				class: "v-pagination__last",
				"data-testid": "v-pagination-last"
			}, [t.last ? t.last(C.value.last) : K(ob, Y({ _as: "VPaginationBtn" }, C.value.last), null)])
		])] })), {};
	}
}), NT = Q({
	color: String,
	prevIcon: {
		type: fh,
		default: "$prev"
	},
	nextIcon: {
		type: fh,
		default: "$next"
	},
	firstIcon: {
		type: fh,
		default: "$first"
	},
	lastIcon: {
		type: fh,
		default: "$last"
	},
	itemsPerPageText: {
		type: String,
		default: "$vuetify.dataFooter.itemsPerPageText"
	},
	pageText: {
		type: String,
		default: "$vuetify.dataFooter.pageText"
	},
	firstPageLabel: {
		type: String,
		default: "$vuetify.dataFooter.firstPage"
	},
	prevPageLabel: {
		type: String,
		default: "$vuetify.dataFooter.prevPage"
	},
	nextPageLabel: {
		type: String,
		default: "$vuetify.dataFooter.nextPage"
	},
	lastPageLabel: {
		type: String,
		default: "$vuetify.dataFooter.lastPage"
	},
	itemsPerPageOptions: {
		type: Array,
		default: () => [
			{
				value: 10,
				title: "10"
			},
			{
				value: 25,
				title: "25"
			},
			{
				value: 50,
				title: "50"
			},
			{
				value: 100,
				title: "100"
			},
			{
				value: -1,
				title: "$vuetify.dataFooter.itemsPerPageAll"
			}
		]
	},
	showCurrentPage: Boolean,
	...Bf(jT({ showFirstLastPage: !0 }), ["showFirstLastPage"])
}, "VDataTableFooter"), PT = $()({
	name: "VDataTableFooter",
	props: NT(),
	setup(e, { slots: t }) {
		let { t: n } = zh(), r = Wm("VSelect"), { page: i, pageCount: a, startIndex: o, stopIndex: s, itemsLength: c, itemsPerPage: l, setItemsPerPage: u } = dT(), d = X(() => e.itemsPerPageOptions.map((e) => /* @__PURE__ */ Vu(e) ? {
			value: e,
			title: e === -1 ? n("$vuetify.dataFooter.itemsPerPageAll") : String(e)
		} : {
			...e,
			title: isNaN(Number(e.title)) ? n(e.title) : e.title
		}));
		return uh(() => {
			let f = MT.filterProps(e);
			return G("div", { class: "v-data-table-footer" }, [
				t.prepend?.(),
				G("div", { class: "v-data-table-footer__items-per-page" }, [G("span", null, [n(e.itemsPerPageText)]), K(nw, {
					items: d.value,
					itemColor: e.color,
					modelValue: l.value,
					"onUpdate:modelValue": (e) => u(Number(e)),
					density: "compact",
					variant: r.value?.variant ?? "outlined",
					"aria-label": n(e.itemsPerPageText),
					hideDetails: !0
				}, null)]),
				G("div", { class: "v-data-table-footer__info" }, [G("div", null, [n(e.pageText, c.value ? o.value + 1 : 0, s.value, c.value)])]),
				G("div", { class: "v-data-table-footer__pagination" }, [K(MT, Y({
					modelValue: i.value,
					"onUpdate:modelValue": (e) => i.value = e,
					density: "comfortable",
					firstAriaLabel: e.firstPageLabel,
					lastAriaLabel: e.lastPageLabel,
					length: a.value,
					nextAriaLabel: e.nextPageLabel,
					previousAriaLabel: e.prevPageLabel,
					rounded: !0,
					showFirstLastPage: !0,
					totalVisible: +!!e.showCurrentPage,
					variant: "plain"
				}, Hf(f, ["color"])), null)])
			]);
		}), {};
	}
}), FT = Jm({
	align: {
		type: String,
		default: "start"
	},
	fixed: {
		type: [Boolean, String],
		default: !1
	},
	fixedOffset: [Number, String],
	fixedEndOffset: [Number, String],
	height: [Number, String],
	lastFixed: Boolean,
	firstFixedEnd: Boolean,
	noPadding: Boolean,
	indent: [Number, String],
	empty: Boolean,
	tag: String,
	width: [Number, String],
	maxWidth: [Number, String],
	nowrap: Boolean
}, (e, { slots: t }) => {
	let n = e.tag ?? "td", r = /* @__PURE__ */ Bu(e.fixed) ? e.fixed : e.fixed ? "start" : "none";
	return K(n, {
		class: j([
			"v-data-table__td",
			{
				"v-data-table-column--fixed": r === "start",
				"v-data-table-column--fixed-end": r === "end",
				"v-data-table-column--last-fixed": e.lastFixed,
				"v-data-table-column--first-fixed-end": e.firstFixedEnd,
				"v-data-table-column--no-padding": e.noPadding,
				"v-data-table-column--nowrap": e.nowrap,
				"v-data-table-column--empty": e.empty
			},
			`v-data-table-column--align-${e.align}`
		]),
		style: {
			height: Z(e.height),
			width: Z(e.width),
			maxWidth: Z(e.maxWidth),
			left: r === "start" ? Z(e.fixedOffset || null) : void 0,
			right: r === "end" ? Z(e.fixedEndOffset || null) : void 0,
			paddingInlineStart: e.indent ? Z(e.indent) : void 0
		}
	}, { default: () => [t.default?.()] });
}), IT = Q({ headers: Array }, "DataTable-header"), LT = Symbol.for("vuetify:data-table-headers"), RT = {
	title: "",
	sortable: !1
}, zT = {
	...RT,
	width: 48
};
function BT(e = []) {
	let t = e.map((e) => ({
		element: e,
		priority: 0
	}));
	return {
		enqueue: (e, n) => {
			let r = !1;
			for (let i = 0; i < t.length; i++) if (t[i].priority > n) {
				t.splice(i, 0, {
					element: e,
					priority: n
				}), r = !0;
				break;
			}
			r || t.push({
				element: e,
				priority: n
			});
		},
		size: () => t.length,
		count: () => {
			let e = 0;
			if (!t.length) return 0;
			let n = Math.floor(t[0].priority);
			for (let r = 0; r < t.length; r++) Math.floor(t[r].priority) === n && (e += 1);
			return e;
		},
		dequeue: () => t.shift()
	};
}
function VT(e, t = []) {
	if (!e.children) t.push(e);
	else for (let n of e.children) VT(n, t);
	return t;
}
function HT(e, t = /* @__PURE__ */ new Set()) {
	for (let n of e) n.key && t.add(n.key), n.children && HT(n.children, t);
	return t;
}
function UT(e) {
	if (e.key) {
		if (e.key === "data-table-group") return RT;
		if (["data-table-expand", "data-table-select"].includes(e.key)) return zT;
	}
}
function WT(e, t = 0) {
	return e.children ? Math.max(t, ...e.children.map((e) => WT(e, t + 1))) : t;
}
function GT(e) {
	let t = !1;
	function n(e, r, i = "none") {
		if (e) {
			if (i !== "none" && (e.fixed = i), e.fixed === !0 && (e.fixed = "start"), e.fixed === r) {
				if (e.children) {
					if (r === "start") for (let t = e.children.length - 1; t >= 0; t--) n(e.children[t], r, r);
					else for (let t = 0; t < e.children.length; t++) n(e.children[t], r, r);
				} else !t && r === "start" ? e.lastFixed = !0 : !t && r === "end" ? e.firstFixedEnd = !0 : isNaN(Number(e.width)) ? Au(`Multiple fixed columns should have a static width (key: ${e.key})`) : e.minWidth = Math.max(Number(e.width) || 0, Number(e.minWidth) || 0), t = !0;
			} else if (e.children) {
				if (r === "start") for (let t = e.children.length - 1; t >= 0; t--) n(e.children[t], r);
				else for (let t = 0; t < e.children.length; t++) n(e.children[t], r);
			} else t = !1;
		}
	}
	for (let t = e.length - 1; t >= 0; t--) n(e[t], "start");
	for (let t = 0; t < e.length; t++) n(e[t], "end");
	let r = 0;
	for (let t = 0; t < e.length; t++) r = KT(e[t], r);
	let i = 0;
	for (let t = e.length - 1; t >= 0; t--) i = qT(e[t], i);
}
function KT(e, t = 0) {
	if (!e) return t;
	if (e.children) {
		e.fixedOffset = t;
		for (let n of e.children) t = KT(n, t);
	} else e.fixed && e.fixed !== "end" && (e.fixedOffset = t, t += parseFloat(e.width || "0") || 0);
	return t;
}
function qT(e, t = 0) {
	if (!e) return t;
	if (e.children) {
		e.fixedEndOffset = t;
		for (let n of e.children) t = qT(n, t);
	} else e.fixed === "end" && (e.fixedEndOffset = t, t += parseFloat(e.width || "0") || 0);
	return t;
}
function JT(e, t) {
	let n = [], r = 0, i = BT(e);
	for (; i.size() > 0;) {
		let e = i.count(), a = [], o = 1;
		for (; e > 0;) {
			let { element: n, priority: s } = i.dequeue(), c = t - r - WT(n);
			if (a.push({
				...n,
				rowspan: c ?? 1,
				colspan: n.children ? VT(n).length : 1
			}), n.children) for (let e of n.children) {
				let t = s % 1 + o / 10 ** (r + 2);
				i.enqueue(e, r + c + t);
			}
			o += 1, --e;
		}
		r += 1, n.push(a);
	}
	return {
		columns: e.map((e) => VT(e)).flat(),
		headers: n
	};
}
function YT(e) {
	let t = [];
	for (let n of e) {
		let e = {
			...UT(n),
			...n
		}, r = e.key ?? (/* @__PURE__ */ Bu(e.value) ? e.value : null), i = e.value ?? r ?? null, a = {
			...e,
			key: r,
			value: i,
			sortable: e.sortable ?? (e.key != null || !!e.sort),
			children: e.children ? YT(e.children) : void 0
		};
		t.push(a);
	}
	return t;
}
function XT(e, t) {
	let n = /* @__PURE__ */ N([]), r = /* @__PURE__ */ N([]), i = /* @__PURE__ */ N({}), a = /* @__PURE__ */ N({}), o = /* @__PURE__ */ N({});
	wr(() => {
		let s = (e.headers || Object.keys(e.items[0] ?? {}).map((e) => ({
			key: e,
			title: ie(e)
		}))).slice(), c = HT(s);
		t?.groupBy?.value.length && !c.has("data-table-group") && s.unshift({
			key: "data-table-group",
			title: "Group"
		}), t?.showSelect?.value && !c.has("data-table-select") && s.unshift({ key: "data-table-select" }), t?.showExpand?.value && !c.has("data-table-expand") && s.push({ key: "data-table-expand" });
		let l = YT(s);
		GT(l);
		let u = JT(l, Math.max(...l.map((e) => WT(e))) + 1);
		n.value = u.headers, r.value = u.columns;
		let d = u.headers.flat(1);
		i.value = {}, a.value = {}, o.value = {};
		for (let e of d) e.key && (e.sortable && (e.sort && (i.value[e.key] = e.sort), e.sortRaw && (a.value[e.key] = e.sortRaw)), e.filter && (o.value[e.key] = e.filter));
	});
	let s = {
		headers: n,
		columns: r,
		sortFunctions: i,
		sortRawFunctions: a,
		filterFunctions: o
	};
	return yr(LT, s), s;
}
function ZT() {
	let e = br(LT);
	if (!e) throw Error("Missing headers!");
	return e;
}
// node_modules/vuetify/lib/components/VDataTable/composables/loading.js
function QT(e, t) {
	return {
		active: X(() => {
			let t = e();
			return t != null && t !== !1 && t !== "false";
		}),
		side: X(() => {
			let t = e();
			return /* @__PURE__ */ Uu(t) && t.side ? t.side : "start";
		}),
		color: X(() => {
			let n = e();
			return /* @__PURE__ */ Uu(n) && n.color ? n.color : /* @__PURE__ */ Bu(n) && n !== "true" ? n : t();
		})
	};
}
// node_modules/vuetify/lib/components/VDataTable/VDataTableHeaders.js
var $T = Q({
	color: String,
	disableSort: Boolean,
	fixedHeader: Boolean,
	multiSort: Boolean,
	initialSortOrder: String,
	sortIcon: { type: fh },
	sortAscIcon: {
		type: fh,
		default: "$sortAsc"
	},
	sortDescIcon: {
		type: fh,
		default: "$sortDesc"
	},
	headerProps: { type: Object },
	selectAllLabel: {
		type: String,
		default: "$vuetify.dataTable.ariaLabel.selectAll"
	},
	sticky: Boolean,
	...zv(),
	...qg(),
	...wy()
}, "VDataTableHeaders"), eE = $()({
	name: "VDataTableHeaders",
	props: $T(),
	setup(e, { slots: t }) {
		let { t: n } = zh(), { toggleSort: r, sortBy: i, isSorted: a } = DT(), { someSelected: o, allSelected: s, selectAll: c, showSelectAll: l } = xT(), { columns: u, headers: d } = ZT(), { loaderClasses: f } = Ty(e), p = Wm("VSelect");
		function m(t, n) {
			if (!(e.sticky || e.fixedHeader) && !t.fixed) return;
			let r = /* @__PURE__ */ Bu(t.fixed) ? t.fixed : t.fixed ? "start" : "none";
			return {
				position: "sticky",
				left: r === "start" ? Z(t.fixedOffset) : void 0,
				right: r === "end" ? Z(t.fixedEndOffset) : void 0,
				top: e.sticky || e.fixedHeader ? `calc(var(--v-table-header-height) * ${n})` : void 0
			};
		}
		function h(t, n) {
			t.key === "Enter" && !e.disableSort && r(n, t);
		}
		function g(t) {
			switch (i.value.find((e) => e.key === t.key)?.order) {
				case "asc": return e.sortAscIcon;
				case "desc": return e.sortDescIcon;
				default: return e.sortIcon || (e.initialSortOrder === "asc" ? e.sortAscIcon : e.sortDescIcon);
			}
		}
		let { backgroundColorClasses: _, backgroundColorStyles: v } = sv(() => e.color), { displayClasses: y, mobile: b } = Jg(e), x = QT(() => e.loading, () => e.color), S = X(() => ({
			headers: d.value,
			columns: u.value,
			toggleSort: r,
			isSorted: a,
			sortBy: i.value,
			someSelected: o.value,
			allSelected: s.value,
			selectAll: c,
			getSortIcon: g
		})), C = X(() => [
			"v-data-table__th",
			{ "v-data-table__th--sticky": e.sticky || e.fixedHeader },
			y.value,
			f.value
		]), w = ({ column: u, x: d, y: f }) => {
			let p = u.key === "data-table-select" || u.key === "data-table-expand", y = u.key === "data-table-group" && u.width === 0 && !u.title, b = Y(e.headerProps ?? {}, u.headerProps ?? {}), x = u.sortable && !e.disableSort, S = x ? i.value.find((e) => e.key === u.key) : void 0;
			return K(FT, Y({
				tag: "th",
				"aria-sort": S?.order === "asc" ? "ascending" : S?.order === "desc" ? "descending" : void 0,
				align: u.align,
				class: [{
					"v-data-table__th--sortable": x,
					"v-data-table__th--sorted": a(u),
					"v-data-table__th--fixed": u.fixed
				}, ...C.value],
				style: {
					width: Z(u.width),
					minWidth: Z(u.minWidth),
					maxWidth: Z(u.maxWidth),
					...m(u, f)
				},
				colspan: u.colspan,
				rowspan: u.rowspan,
				fixed: u.fixed,
				nowrap: u.nowrap,
				lastFixed: u.lastFixed,
				firstFixedEnd: u.firstFixedEnd,
				noPadding: p,
				empty: y,
				tabindex: x ? 0 : void 0,
				onClick: x ? (e) => r(u, e) : void 0,
				onKeydown: x ? (e) => h(e, u) : void 0
			}, b), { default: () => {
				let d = `header.${u.key}`, f = {
					column: u,
					selectAll: c,
					isSorted: a,
					toggleSort: r,
					sortBy: i.value,
					someSelected: o.value,
					allSelected: s.value,
					getSortIcon: g
				};
				return t[d] ? t[d](f) : y ? "" : u.key === "data-table-select" ? t["header.data-table-select"]?.(f) ?? (l.value && K(Mb, {
					"aria-label": n(e.selectAllLabel),
					color: e.color,
					density: e.density,
					modelValue: s.value,
					indeterminate: o.value && !s.value,
					"onUpdate:modelValue": c
				}, null)) : G("div", { class: "v-data-table-header__content" }, [
					G("span", null, [u.title]),
					u.sortable && !e.disableSort && K(sy, {
						key: "icon",
						class: "v-data-table-header__sort-icon",
						icon: g(u)
					}, null),
					e.multiSort && a(u) && G("div", {
						key: "badge",
						class: j(["v-data-table-header__sort-badge", ..._.value]),
						style: A(v.value)
					}, [i.value.findIndex((e) => e.key === u.key) + 1])
				]);
			} });
		}, T = () => {
			let l = X(() => u.value.filter((t) => t?.sortable && !e.disableSort)), f = u.value.find((e) => e.key === "data-table-select"), m = X({
				get: () => l.value.filter(({ key: e }) => i.value.some((t) => t.key === e)),
				set: (e) => {
					let t = qf(e), n = i.value.map((e) => e.key);
					t.filter(({ key: e }) => !n.includes(e)).forEach((e) => r(e)), Zn(() => i.value = i.value.filter(({ key: e }) => t.some((t) => t.key === e)));
				}
			});
			function h() {
				return K(nw, {
					modelValue: m.value,
					"onUpdate:modelValue": (e) => m.value = e,
					chips: !0,
					color: e.color,
					class: "v-data-table__td-sort-select",
					clearable: !0,
					density: "default",
					items: l.value,
					label: n("$vuetify.dataTable.sortBy"),
					multiple: e.multiSort,
					variant: p.value?.variant ?? "underlined",
					returnObject: !0,
					"onClick:clear": () => i.value = []
				}, { chip: ({ internalItem: e }) => K(rx, {
					onClick: e.raw.sortable ? () => r(e.raw, void 0, !0) : void 0,
					onMousedown: (e) => {
						e.preventDefault(), e.stopPropagation();
					}
				}, { default: () => [e.title, K(sy, {
					class: j(["v-data-table__td-sort-icon", a(e.raw) && "v-data-table__td-sort-icon-active"]),
					icon: g(e.raw),
					size: "small"
				}, null)] }) });
			}
			function _() {
				return K(Mb, {
					"aria-label": n(e.selectAllLabel),
					class: "v-data-table-header__select-all",
					color: e.color,
					density: "compact",
					modelValue: s.value,
					indeterminate: o.value && !s.value,
					"onUpdate:modelValue": () => c(!s.value)
				}, null);
			}
			return K(FT, Y({
				tag: "th",
				class: [...C.value],
				colspan: d.value.length + 1
			}, e.headerProps), { default: () => [G("div", { class: "v-data-table-header__content" }, [t["mobile.header"]?.(S.value) ?? G(V, null, [l.value.length > 0 && h(), f && _()])])] });
		}, E = X(() => {
			if (t["mobile.header"]) return !0;
			let n = u.value.some((t) => t?.sortable && !e.disableSort), r = u.value.some((e) => e.key === "data-table-select");
			return n || r;
		});
		uh(() => b.value ? G(V, null, [E.value && G("tr", null, [K(T, null, null)])]) : G(V, null, [t.headers ? t.headers(S.value) : d.value.map((e, t) => G("tr", null, [e.map((e, n) => K(w, {
			key: e.key ?? n,
			column: e,
			x: n,
			y: t
		}, null))])), x.active.value && ["start", "both"].includes(x.side.value) && G("tr", { class: "v-data-table-progress" }, [G("th", { colspan: u.value.length }, [K(Ey, {
			name: "v-data-table-progress",
			absolute: !0,
			active: !0,
			color: x.color.value,
			indeterminate: !0
		}, { default: t.loader })])])]));
	}
}), tE = Q({
	item: {
		type: Object,
		required: !0
	},
	groupCollapseIcon: {
		type: fh,
		default: "$tableGroupCollapse"
	},
	groupExpandIcon: {
		type: fh,
		default: "$tableGroupExpand"
	},
	selectGroupLabel: {
		type: String,
		default: "$vuetify.dataTable.ariaLabel.selectGroup"
	},
	...zv()
}, "VDataTableGroupHeaderRow"), nE = $()({
	name: "VDataTableGroupHeaderRow",
	props: tE(),
	setup(e, { slots: t }) {
		let { t: n } = zh(), { isGroupOpen: r, toggleGroup: i, extractRows: a } = Qw(), { isSelected: o, isSomeSelected: s, select: c } = xT(), { columns: l } = ZT(), u = X(() => a([e.item])), d = /* @__PURE__ */ L(() => l.value.length - +!!l.value.some((e) => e.key === "data-table-select"));
		return () => G("tr", {
			class: "v-data-table-group-header-row",
			style: { "--v-data-table-group-header-row-depth": e.item.depth }
		}, [l.value.map((a) => {
			if (a.key === "data-table-group") {
				let n = r(e.item) ? e.groupCollapseIcon : e.groupExpandIcon, a = () => i(e.item);
				return t["data-table-group"]?.({
					item: e.item,
					count: u.value.length,
					props: {
						icon: n,
						onClick: a
					}
				}) ?? K(FT, {
					class: "v-data-table-group-header-row__column",
					colspan: d.value
				}, { default: () => [
					K(ob, {
						size: "small",
						variant: "text",
						icon: n,
						onClick: a
					}, null),
					G("span", null, [e.item.value]),
					G("span", null, [
						q("("),
						u.value.length,
						q(")")
					])
				] });
			}
			if (a.key === "data-table-select") {
				let r = u.value.filter((e) => e.selectable), i = r.length > 0 && o(r), a = s(r) && !i, l = (e) => c(r, e);
				return t["data-table-select"]?.({ props: {
					modelValue: i,
					indeterminate: a,
					"onUpdate:modelValue": l
				} }) ?? K(FT, {
					class: "v-data-table__td--select-row",
					noPadding: !0
				}, { default: () => [K(Mb, {
					"aria-label": n(e.selectGroupLabel),
					density: e.density,
					disabled: r.length === 0,
					modelValue: i,
					indeterminate: a,
					"onUpdate:modelValue": l
				}, null)] });
			}
			return "";
		})]);
	}
}), rE = Q({
	color: String,
	index: Number,
	item: Object,
	cellProps: [Object, Function],
	collapseIcon: {
		type: fh,
		default: "$collapse"
	},
	expandIcon: {
		type: fh,
		default: "$expand"
	},
	selectRowLabel: {
		type: String,
		default: "$vuetify.dataTable.ariaLabel.selectRow"
	},
	getMatches: Function,
	onClick: lp(),
	onContextmenu: lp(),
	onDblclick: lp(),
	...zv(),
	...qg()
}, "VDataTableRow"), iE = $()({
	name: "VDataTableRow",
	props: rE(),
	setup(e, { slots: t }) {
		let { t: n } = zh(), { displayClasses: r, mobile: i } = Jg(e, "v-data-table__tr"), { isSelected: a, toggleSelect: o, someSelected: s, allSelected: c, selectAll: l } = xT(), { isExpanded: u, toggleExpand: d } = qw(), { toggleSort: f, sortBy: p, isSorted: m } = DT(), { columns: h } = ZT();
		uh(() => G("tr", {
			class: j([
				"v-data-table__tr",
				{ "v-data-table__tr--clickable": !!(e.onClick || e.onContextmenu || e.onDblclick) },
				r.value
			]),
			"data-selected": e.item && a([e.item]) || void 0,
			"data-expanded": e.item && u(e.item) || void 0,
			onClick: e.onClick,
			onContextmenu: e.onContextmenu,
			onDblclick: e.onDblclick
		}, [e.item && h.value.map((r, h) => {
			let g = e.item, _ = `item.${r.key}`, v = `header.${r.key}`, y = {
				index: e.index,
				item: g.raw,
				internalItem: g,
				value: jf(g.columns, r.key),
				column: r,
				isSelected: a,
				toggleSelect: o,
				isExpanded: u,
				toggleExpand: d
			}, b = {
				column: r,
				selectAll: l,
				isSorted: m,
				toggleSort: f,
				sortBy: p.value,
				someSelected: s.value,
				allSelected: c.value,
				getSortIcon: () => ""
			}, x = /* @__PURE__ */ zu(e.cellProps) ? e.cellProps({
				index: y.index,
				item: y.item,
				internalItem: y.internalItem,
				value: y.value,
				column: r
			}) : e.cellProps, S = /* @__PURE__ */ zu(r.cellProps) ? r.cellProps({
				index: y.index,
				item: y.item,
				internalItem: y.internalItem,
				value: y.value
			}) : r.cellProps, C = r.key === "data-table-select" || r.key === "data-table-expand", w = r.key === "data-table-group" && r.width === 0 && !r.title;
			return K(FT, Y({
				key: r.key ?? h,
				align: r.align,
				indent: r.indent,
				class: {
					"v-data-table__td--expanded-row": r.key === "data-table-expand",
					"v-data-table__td--select-row": r.key === "data-table-select"
				},
				fixed: r.fixed,
				fixedOffset: r.fixedOffset,
				fixedEndOffset: r.fixedEndOffset,
				lastFixed: r.lastFixed,
				firstFixedEnd: r.firstFixedEnd,
				maxWidth: i.value ? void 0 : r.maxWidth,
				noPadding: C,
				empty: w,
				nowrap: r.nowrap,
				width: i.value ? void 0 : r.width
			}, x, S), { default: () => {
				if (r.key === "data-table-select") return t["item.data-table-select"]?.({
					...y,
					props: {
						color: e.color,
						disabled: !g.selectable,
						modelValue: a([g]),
						onClick: du(() => o(g), ["stop"])
					}
				}) ?? K(Mb, {
					"aria-label": n(e.selectRowLabel),
					color: e.color,
					disabled: !g.selectable,
					density: e.density,
					modelValue: a([g]),
					onClick: du((t) => o(g, e.index, t), ["stop"])
				}, null);
				if (r.key === "data-table-expand") return t["item.data-table-expand"]?.({
					...y,
					props: {
						icon: u(g) ? e.collapseIcon : e.expandIcon,
						size: "small",
						variant: "text",
						onClick: du(() => d(g), ["stop"])
					}
				}) ?? K(ob, {
					icon: u(g) ? e.collapseIcon : e.expandIcon,
					size: "small",
					variant: "text",
					onClick: du(() => d(g), ["stop"])
				}, null);
				if (t[_] && !i.value) return t[_](y);
				let s = M(y.value), c = e.getMatches?.(g)?.[r.key], l = c?.length ? K(sx, {
					text: s,
					matches: c
				}, null) : s;
				return i.value ? G(V, null, [G("div", { class: "v-data-table__td-title" }, [t[v]?.(b) ?? r.title]), G("div", { class: "v-data-table__td-value" }, [t[_]?.(y) ?? l])]) : l;
			} });
		})]));
	}
}), aE = Q({
	color: String,
	loading: [
		Boolean,
		String,
		Object
	],
	loadingText: {
		type: String,
		default: "$vuetify.dataIterator.loadingText"
	},
	hideNoData: Boolean,
	items: {
		type: Array,
		default: () => []
	},
	noDataText: {
		type: String,
		default: "$vuetify.noDataText"
	},
	rowProps: [Object, Function],
	cellProps: [Object, Function],
	expandTransition: {
		type: null,
		default: () => ({ component: X_ }),
		validator: (e) => e !== !0
	},
	...Bf(rE(), [
		"collapseIcon",
		"expandIcon",
		"density",
		"getMatches"
	]),
	...Bf(tE(), [
		"groupCollapseIcon",
		"groupExpandIcon",
		"density"
	]),
	...qg()
}, "VDataTableRows"), oE = $()({
	name: "VDataTableRows",
	inheritAttrs: !1,
	props: aE(),
	setup(e, { attrs: t, slots: n }) {
		let { columns: r } = ZT(), { expandOnClick: i, toggleExpand: a, isExpanded: o } = qw(), { isSelected: s, toggleSelect: c } = xT(), { toggleGroup: l, isGroupOpen: u } = Qw(), { t: d } = zh(), { mobile: f } = Jg(e);
		return uh(() => {
			let p = Bf(e, [
				"groupCollapseIcon",
				"groupExpandIcon",
				"density"
			]);
			return e.loading && (!e.items.length || n.loading) ? G("tr", {
				class: "v-data-table-rows-loading",
				key: "loading"
			}, [G("td", { colspan: r.value.length }, [n.loading?.() ?? d(e.loadingText)])]) : !e.loading && !e.items.length && !e.hideNoData ? G("tr", {
				class: "v-data-table-rows-no-data",
				key: "no-data"
			}, [G("td", { colspan: r.value.length }, [n["no-data"]?.() ?? d(e.noDataText)])]) : G(V, null, [e.items.map((d, m) => {
				if (d.type === "group") {
					let e = {
						index: m,
						item: d,
						columns: r.value,
						isExpanded: o,
						toggleExpand: a,
						isSelected: s,
						toggleSelect: c,
						toggleGroup: l,
						isGroupOpen: u
					};
					return n["group-header"] ? n["group-header"](e) : K(nE, Y({
						key: `group-header_${d.id}`,
						item: d
					}, ih(t, ":groupHeader", () => e), p), n);
				}
				if (d.type === "group-summary") {
					let e = {
						index: m,
						item: d,
						columns: r.value,
						toggleGroup: l
					};
					return n["group-summary"]?.(e) ?? "";
				}
				let h = {
					index: d.virtualIndex ?? m,
					item: d.raw,
					internalItem: d,
					columns: r.value,
					isExpanded: o,
					toggleExpand: a,
					isSelected: s,
					toggleSelect: c
				}, g = {
					...h,
					props: Y({
						key: `item_${d.key ?? d.index}`,
						onClick: i.value ? () => {
							a(d);
						} : void 0,
						index: m,
						item: d,
						color: e.color,
						cellProps: e.cellProps,
						collapseIcon: e.collapseIcon,
						expandIcon: e.expandIcon,
						density: e.density,
						mobile: f.value,
						getMatches: e.getMatches
					}, ih(t, ":row", () => h), /* @__PURE__ */ zu(e.rowProps) ? e.rowProps({
						item: h.item,
						index: h.index,
						internalItem: h.internalItem,
						isExpanded: h.isExpanded,
						isSelected: h.isSelected
					}) : e.rowProps)
				};
				return G(V, { key: g.props.key }, [n.item ? n.item(g) : K(iE, g.props, n), n["expanded-row"] ? o(d) && n["expanded-row"](h) : n.expanded && G("tr", { class: "v-data-table__tr--expanded" }, [G("td", { colspan: r.value.length }, [e.expandTransition ? K(_v, { transition: e.expandTransition }, { default: () => [o(d) ? G("div", null, [n.expanded(h)]) : null] }) : o(d) && G("div", null, [n.expanded(h)])])])]);
			})]);
		}), {};
	}
}), sE = Q({
	gridlines: {
		type: [Boolean, String],
		default: "horizontal",
		validator: (e) => /* @__PURE__ */ Hu(e) || [
			"horizontal",
			"vertical",
			"all"
		].includes(e)
	},
	fixedHeader: Boolean,
	fixedFooter: Boolean,
	height: [Number, String],
	hover: Boolean,
	striped: {
		type: String,
		default: null,
		validator: (e) => ["even", "odd"].includes(e)
	},
	...Fm(),
	...zv(),
	...F_(),
	...a_()
}, "VTable"), cE = $()({
	name: "VTable",
	inheritAttrs: !1,
	props: sE(),
	setup(e, { attrs: t, slots: n, emit: r }) {
		let { themeClasses: i } = __(e), { densityClasses: a } = Bv(e), o = X(() => e.gridlines === !1 ? "none" : e.gridlines === !0 ? "all" : e.gridlines);
		return uh(() => {
			let [r, s] = Vf(t, [/^aria-label/]);
			return K(e.tag, Y(s, {
				class: [
					"v-table",
					`v-table--gridlines-${o.value}`,
					{
						"v-table--fixed-height": !!e.height,
						"v-table--fixed-header": e.fixedHeader,
						"v-table--fixed-footer": e.fixedFooter,
						"v-table--has-top": !!n.top,
						"v-table--has-bottom": !!n.bottom,
						"v-table--hover": e.hover,
						"v-table--striped-even": e.striped === "even",
						"v-table--striped-odd": e.striped === "odd"
					},
					i.value,
					a.value,
					e.class
				],
				style: e.style
			}), { default: () => [
				n.top?.(),
				n.default ? G("div", {
					class: "v-table__wrapper",
					style: { height: Z(e.height) }
				}, [G("table", ve(Cs(r)), [n.caption?.(), n.default()])]) : n.wrapper?.(),
				n.bottom?.()
			] });
		}), {};
	}
}), lE = Q({
	items: {
		type: Array,
		default: () => []
	},
	itemValue: {
		type: [
			String,
			Array,
			Function
		],
		default: "id"
	},
	itemSelectable: {
		type: [
			String,
			Array,
			Function
		],
		default: null
	},
	rowProps: [Object, Function],
	cellProps: [Object, Function],
	returnObject: Boolean
}, "DataTable-items");
function uE(e, t, n, r) {
	let i = e.returnObject ? t : Mf(t, e.itemValue), a = Mf(t, e.itemSelectable, !0), o = r.reduce((e, n) => (n.key != null && (e[n.key] = Mf(t, n.value)), e), {});
	return {
		type: "item",
		key: e.returnObject ? Mf(t, e.itemValue) : i,
		index: n,
		value: i,
		selectable: a,
		columns: o,
		raw: t
	};
}
function dE(e, t, n) {
	return t.map((t, r) => uE(e, t, r, n));
}
function fE(e, t) {
	return { items: X(() => dE(e, e.items, t.value)) };
}
// node_modules/vuetify/lib/components/VDataTable/VDataTable.js
var pE = Q({
	...aE(),
	hideDefaultBody: Boolean,
	hideDefaultFooter: Boolean,
	hideDefaultHeader: Boolean,
	width: [String, Number],
	search: String,
	...Ww(),
	...Jw(),
	...IT(),
	...lE(),
	...vT(),
	...ST(),
	...Hf($T(), ["multiSort", "initialSortOrder"]),
	...sE()
}, "DataTable"), mE = Q({
	...sT(),
	...pE(),
	...KC(),
	...NT()
}, "VDataTable");
$()({
	name: "VDataTable",
	props: mE(),
	emits: {
		"update:modelValue": (e) => !0,
		"update:page": (e) => !0,
		"update:itemsPerPage": (e) => !0,
		"update:sortBy": (e) => !0,
		"update:options": (e) => !0,
		"update:groupBy": (e) => !0,
		"update:expanded": (e) => !0,
		"update:opened": (e) => !0,
		"update:currentItems": (e) => !0
	},
	setup(e, { attrs: t, slots: n }) {
		let { groupBy: r, opened: i, openAll: a, groupKey: o } = Xw(e), { initialSortOrder: s, sortBy: c, multiSort: l, mustSort: u } = wT(e), { page: d, itemsPerPage: f } = lT(e), { disableSort: p } = /* @__PURE__ */ yn(e), { columns: m, headers: h, sortFunctions: g, sortRawFunctions: _, filterFunctions: v } = XT(e, {
			groupBy: r,
			showSelect: /* @__PURE__ */ L(() => e.showSelect),
			showExpand: /* @__PURE__ */ L(() => e.showExpand)
		}), { items: y } = fE(e, m), b = /* @__PURE__ */ L(() => e.search), { filteredItems: x, getMatches: S } = ZC(e, y, b, {
			transform: (e) => e.columns,
			customKeyFilter: v
		}), { toggleSort: C } = ET({
			initialSortOrder: s,
			sortBy: c,
			multiSort: l,
			mustSort: u,
			page: d
		}), { sortByWithGroups: w, opened: T, extractRows: E, isGroupOpen: D, toggleGroup: ee } = Zw({
			groupBy: r,
			sortBy: c,
			disableSort: p,
			opened: i
		}), { sortedItems: te } = OT(e, x, w, {
			transform: (e) => ({
				...e.raw,
				...e.columns
			}),
			sortFunctions: g,
			sortRawFunctions: _
		});
		rT(T, a, te, r, o);
		let { pageCount: ne, setItemsPerPage: O, prevPage: re, nextPage: k, setPage: ie, paginatedItems: ae } = pT({
			pageBy: X(() => e.pageBy === "auto" ? e.groupBy.length ? "group" : "item" : e.pageBy),
			sortedItems: te,
			paginate: (e) => {
				let t = X(() => I(e).length), { startIndex: n, stopIndex: r, pageCount: i, setItemsPerPage: a, prevPage: o, nextPage: s, setPage: c } = uT({
					page: d,
					itemsPerPage: f,
					itemsLength: t
				}), { paginatedItems: l } = fT({
					items: e,
					startIndex: n,
					stopIndex: r,
					itemsPerPage: f
				});
				return {
					paginatedItems: l,
					pageCount: i,
					setItemsPerPage: a,
					prevPage: o,
					nextPage: s,
					setPage: c
				};
			},
			group: (e) => aT(e, r, T, () => !!n["group-summary"], D, o)
		}), oe = X(() => E(ae.value)), { isSelected: se, select: ce, selectAll: le, toggleSelect: ue, someSelected: de, allSelected: fe } = bT(e, {
			allItems: y,
			filteredItems: x,
			currentPage: oe
		}), { isExpanded: pe, toggleExpand: A } = Kw(e), me = QT(() => e.loading, () => e.color);
		oT({
			page: d,
			itemsPerPage: f,
			sortBy: c,
			groupBy: r,
			search: b
		}), Um({ VDataTableRows: {
			hideNoData: /* @__PURE__ */ L(() => e.hideNoData),
			noDataText: /* @__PURE__ */ L(() => e.noDataText),
			loading: /* @__PURE__ */ L(() => e.loading),
			loadingText: /* @__PURE__ */ L(() => e.loadingText)
		} });
		let he = X(() => ({
			page: d.value,
			itemsPerPage: f.value,
			itemsLength: x.value.length,
			sortBy: c.value,
			pageCount: ne.value,
			toggleSort: C,
			setItemsPerPage: O,
			prevPage: re,
			nextPage: k,
			setPage: ie,
			someSelected: de.value,
			allSelected: fe.value,
			isSelected: se,
			select: ce,
			selectAll: le,
			toggleSelect: ue,
			isExpanded: pe,
			toggleExpand: A,
			isGroupOpen: D,
			toggleGroup: ee,
			items: oe.value.map((e) => e.raw),
			internalItems: oe.value,
			groupedItems: ae.value,
			columns: m.value,
			headers: h.value
		}));
		return uh(() => {
			let r = PT.filterProps(e), i = eE.filterProps(Hf(e, ["multiSort"])), a = oE.filterProps(e), o = cE.filterProps(e);
			return K(cE, Y({
				class: [
					"v-data-table",
					{
						"v-data-table--show-select": e.showSelect,
						"v-data-table--loading": e.loading
					},
					e.class
				],
				style: e.style
			}, o, { fixedHeader: e.fixedHeader || e.sticky }), {
				top: () => n.top?.(he.value),
				caption: n.caption,
				default: () => n.default ? n.default(he.value) : G(V, null, [
					n.colgroup?.(he.value),
					!e.hideDefaultHeader && G("thead", { key: "thead" }, [K(eE, Y(i, { multiSort: !!e.multiSort }), n)]),
					n.thead?.(he.value),
					!e.hideDefaultBody && G("tbody", null, [
						n["body.prepend"]?.(he.value),
						n.body ? n.body(he.value) : K(oE, Y(t, a, {
							items: ae.value,
							getMatches: S
						}), n),
						n["body.append"]?.(he.value),
						me.active.value && ["end", "both"].includes(me.side.value) && G("tr", { class: "v-data-table-progress v-data-table-progress--bottom" }, [G("th", { colspan: m.value.length }, [K(Ey, {
							name: "v-data-table-progress",
							absolute: !0,
							active: !0,
							color: me.color.value,
							indeterminate: !0
						}, { default: n.loader })])])
					]),
					n.tbody?.(he.value),
					n.tfoot?.(he.value)
				]),
				bottom: () => n.bottom ? n.bottom(he.value) : !e.hideDefaultFooter && G(V, null, [K(ox, null, null), K(PT, r, { prepend: n["footer.prepend"] })])
			});
		}), {};
	}
});
// node_modules/vuetify/lib/components/VDataTable/VDataTableServer.js
var hE = Q({
	itemsLength: {
		type: [Number, String],
		required: !0
	},
	...sT(),
	...pE(),
	...NT()
}, "VDataTableServer"), gE = $()({
	name: "VDataTableServer",
	props: hE(),
	emits: {
		"update:modelValue": (e) => !0,
		"update:page": (e) => !0,
		"update:itemsPerPage": (e) => !0,
		"update:sortBy": (e) => !0,
		"update:options": (e) => !0,
		"update:expanded": (e) => !0,
		"update:groupBy": (e) => !0,
		"update:opened": (e) => !0
	},
	setup(e, { attrs: t, slots: n }) {
		let { groupBy: r, opened: i, openAll: a, groupKey: o } = Xw(e), { initialSortOrder: s, sortBy: c, multiSort: l, mustSort: u } = wT(e), { page: d, itemsPerPage: f } = lT(e), { disableSort: p } = /* @__PURE__ */ yn(e), m = X(() => parseInt(e.itemsLength, 10)), { columns: h, headers: g } = XT(e, {
			groupBy: r,
			showSelect: /* @__PURE__ */ L(() => e.showSelect),
			showExpand: /* @__PURE__ */ L(() => e.showExpand)
		}), { items: _ } = fE(e, h), { toggleSort: v } = ET({
			initialSortOrder: s,
			sortBy: c,
			multiSort: l,
			mustSort: u,
			page: d
		}), { opened: y, isGroupOpen: b, toggleGroup: x, extractRows: S } = Zw({
			groupBy: r,
			sortBy: c,
			disableSort: p,
			opened: i
		});
		rT(y, a, _, r, o);
		let { pageCount: C, setItemsPerPage: w, prevPage: T, nextPage: E, setPage: D } = uT({
			page: d,
			itemsPerPage: f,
			itemsLength: m
		}), { flatItems: ee } = aT(_, r, y, () => !!n["group-summary"], b, o), { isSelected: te, select: ne, selectAll: O, toggleSelect: re, someSelected: k, allSelected: ie } = bT(e, {
			allItems: _,
			currentPage: _
		}), { isExpanded: ae, toggleExpand: oe } = Kw(e), se = X(() => S(_.value));
		oT({
			page: d,
			itemsPerPage: f,
			sortBy: c,
			groupBy: r,
			search: /* @__PURE__ */ L(() => e.search)
		}), yr("v-data-table", {
			toggleSort: v,
			sortBy: c
		}), Um({ VDataTableRows: {
			hideNoData: /* @__PURE__ */ L(() => e.hideNoData),
			noDataText: /* @__PURE__ */ L(() => e.noDataText),
			loading: /* @__PURE__ */ L(() => e.loading),
			loadingText: /* @__PURE__ */ L(() => e.loadingText)
		} });
		let ce = X(() => ({
			page: d.value,
			itemsPerPage: f.value,
			itemsLength: m.value,
			sortBy: c.value,
			pageCount: C.value,
			toggleSort: v,
			setItemsPerPage: w,
			prevPage: T,
			nextPage: E,
			setPage: D,
			someSelected: k.value,
			allSelected: ie.value,
			isSelected: te,
			select: ne,
			selectAll: O,
			toggleSelect: re,
			isExpanded: ae,
			toggleExpand: oe,
			isGroupOpen: b,
			toggleGroup: x,
			items: se.value.map((e) => e.raw),
			internalItems: se.value,
			groupedItems: ee.value,
			columns: h.value,
			headers: g.value
		}));
		uh(() => {
			let r = PT.filterProps(e), i = eE.filterProps(Hf(e, ["multiSort"])), a = oE.filterProps(e), o = cE.filterProps(e);
			return K(cE, Y({
				class: [
					"v-data-table",
					{ "v-data-table--loading": e.loading },
					e.class
				],
				style: e.style
			}, o, { fixedHeader: e.fixedHeader || e.sticky }), {
				top: () => n.top?.(ce.value),
				caption: n.caption,
				default: () => n.default ? n.default(ce.value) : G(V, null, [
					n.colgroup?.(ce.value),
					!e.hideDefaultHeader && G("thead", {
						key: "thead",
						class: "v-data-table__thead",
						role: "rowgroup"
					}, [K(eE, Y(i, { multiSort: !!e.multiSort }), n)]),
					n.thead?.(ce.value),
					!e.hideDefaultBody && G("tbody", {
						class: "v-data-table__tbody",
						role: "rowgroup"
					}, [
						n["body.prepend"]?.(ce.value),
						n.body ? n.body(ce.value) : K(oE, Y(t, a, { items: ee.value }), n),
						n["body.append"]?.(ce.value)
					]),
					n.tbody?.(ce.value),
					n.tfoot?.(ce.value)
				]),
				bottom: () => n.bottom ? n.bottom(ce.value) : !e.hideDefaultFooter && G(V, null, [K(ox, null, null), K(PT, r, { prepend: n["footer.prepend"] })])
			});
		});
	}
}), _E = Ym("v-spacer", "div", "VSpacer"), vE = Symbol.for("vuetify:v-expansion-panel"), yE = Q({
	...Fm(),
	...GS()
}, "VExpansionPanelText"), bE = $()({
	name: "VExpansionPanelText",
	props: yE(),
	setup(e, { slots: t }) {
		let n = br(vE);
		if (!n) throw Error("[Vuetify] v-expansion-panel-text needs to be placed inside v-expansion-panel");
		let { hasContent: r, onAfterLeave: i } = KS(e, n.isSelected);
		return uh(() => K(X_, { onAfterLeave: i }, { default: () => [_r(G("div", {
			class: j(["v-expansion-panel-text", e.class]),
			style: A(e.style)
		}, [t.default && r.value && G("div", { class: "v-expansion-panel-text__wrapper" }, [t.default?.()])]), [[Hc, n.isSelected.value]])] })), {};
	}
}), xE = Q({
	color: String,
	expandIcon: {
		type: fh,
		default: "$expand"
	},
	collapseIcon: {
		type: fh,
		default: "$collapse"
	},
	hideActions: Boolean,
	focusable: Boolean,
	static: Boolean,
	ripple: {
		type: [Boolean, Object],
		default: !1
	},
	readonly: Boolean,
	hover: {
		type: Boolean,
		default: !0
	},
	...Fm(),
	...ev()
}, "VExpansionPanelTitle"), SE = $()({
	name: "VExpansionPanelTitle",
	directives: { vRipple: ib },
	props: xE(),
	setup(e, { slots: t }) {
		let n = br(vE);
		if (!n) throw Error("[Vuetify] v-expansion-panel-title needs to be placed inside v-expansion-panel");
		let { backgroundColorClasses: r, backgroundColorStyles: i } = sv(() => e.color), { dimensionStyles: a } = tv(e), o = X(() => ({
			collapseIcon: e.collapseIcon,
			disabled: n.disabled.value,
			expanded: n.isSelected.value,
			expandIcon: e.expandIcon,
			readonly: e.readonly
		})), s = /* @__PURE__ */ L(() => n.isSelected.value ? e.collapseIcon : e.expandIcon);
		return uh(() => _r(G("button", {
			class: j([
				"v-expansion-panel-title",
				{
					"v-expansion-panel-title--active": n.isSelected.value,
					"v-expansion-panel-title--focusable": e.focusable,
					"v-expansion-panel-title--static": e.static,
					"v-expansion-panel-title--hover": e.hover
				},
				r.value,
				e.class
			]),
			style: A([
				i.value,
				a.value,
				e.style
			]),
			type: "button",
			tabindex: n.disabled.value ? -1 : void 0,
			disabled: n.disabled.value,
			"aria-expanded": n.isSelected.value,
			onClick: e.readonly ? void 0 : n.toggle
		}, [
			G("span", { class: "v-expansion-panel-title__overlay" }, null),
			t.default?.(o.value),
			!e.hideActions && K($_, { defaults: { VIcon: { icon: s.value } } }, { default: () => [G("span", { class: "v-expansion-panel-title__icon" }, [t.actions?.(o.value) ?? K(sy, null, null)])] })
		]), [[ib, e.ripple]])), {};
	}
}), CE = Q({
	title: String,
	text: String,
	bgColor: String,
	...Tv(),
	...Zv(),
	...mv(),
	...F_(),
	...xE(),
	...yE()
}, "VExpansionPanel"), wE = $()({
	name: "VExpansionPanel",
	props: CE(),
	emits: { "group:selected": (e) => !0 },
	setup(e, { slots: t }) {
		let n = Qv(e, vE), { backgroundColorClasses: r, backgroundColorStyles: i } = sv(() => e.bgColor), { elevationClasses: a } = Ev(e), { roundedClasses: o, roundedStyles: s } = hv(e), c = /* @__PURE__ */ L(() => n?.disabled.value || e.disabled), l = X(() => n.group.items.value.reduce((e, t, r) => (n.group.selected.value.includes(t.id) && e.push(r), e), [])), u = X(() => {
			let e = n.group.items.value.findIndex((e) => e.id === n.id);
			return !n.isSelected.value && l.value.some((t) => t - e === 1);
		}), d = X(() => {
			let e = n.group.items.value.findIndex((e) => e.id === n.id);
			return !n.isSelected.value && l.value.some((t) => t - e === -1);
		});
		return yr(vE, n), uh(() => {
			let l = !!(t.text || e.text), f = !!(t.title || e.title), p = SE.filterProps(e), m = bE.filterProps(e);
			return K(e.tag, {
				class: j([
					"v-expansion-panel",
					{
						"v-expansion-panel--active": n.isSelected.value,
						"v-expansion-panel--before-active": u.value,
						"v-expansion-panel--after-active": d.value,
						"v-expansion-panel--disabled": c.value
					},
					o.value,
					r.value,
					e.class
				]),
				style: A([
					i.value,
					s.value,
					e.style
				])
			}, { default: () => [G("div", { class: j(["v-expansion-panel__shadow", ...a.value]) }, null), K($_, { defaults: {
				VExpansionPanelTitle: { ...p },
				VExpansionPanelText: { ...m }
			} }, { default: () => [
				f && K(SE, { key: "title" }, { default: () => [t.title ? t.title() : e.title] }),
				l && K(bE, { key: "text" }, { default: () => [t.text ? t.text() : e.text] }),
				t.default?.()
			] })] });
		}), { groupItem: n };
	}
}), TE = [
	"default",
	"accordion",
	"inset",
	"popout"
], EE = Q({
	flat: Boolean,
	gap: [String, Number],
	noDivider: Boolean,
	rounded: {
		type: [
			Boolean,
			Number,
			String,
			Array
		],
		default: void 0
	},
	...Xv(),
	...Bf(CE(), [
		"bgColor",
		"collapseIcon",
		"color",
		"eager",
		"elevation",
		"expandIcon",
		"focusable",
		"hideActions",
		"hover",
		"readonly",
		"ripple",
		"static",
		"tile"
	]),
	...a_(),
	...Fm(),
	...F_(),
	variant: {
		type: String,
		default: "default",
		validator: (e) => TE.includes(e)
	}
}, "VExpansionPanels"), DE = $()({
	name: "VExpansionPanels",
	props: EE(),
	emits: { "update:modelValue": (e) => !0 },
	setup(e, { slots: t }) {
		let { next: n, prev: r } = $v(e, vE), { themeClasses: i } = __(e), a = /* @__PURE__ */ L(() => Array.isArray(e.rounded) ? e.rounded[0] : e.rounded), o = /* @__PURE__ */ L(() => Array.isArray(e.rounded) ? e.rounded[1] : void 0), { roundedClasses: s, roundedStyles: c } = hv(a), l = /* @__PURE__ */ L(() => e.variant && `v-expansion-panels--variant-${e.variant}`);
		return Um({ VExpansionPanel: {
			bgColor: /* @__PURE__ */ L(() => e.bgColor),
			collapseIcon: /* @__PURE__ */ L(() => e.collapseIcon),
			color: /* @__PURE__ */ L(() => e.color),
			eager: /* @__PURE__ */ L(() => e.eager),
			elevation: /* @__PURE__ */ L(() => e.elevation),
			expandIcon: /* @__PURE__ */ L(() => e.expandIcon),
			focusable: /* @__PURE__ */ L(() => e.focusable),
			hideActions: /* @__PURE__ */ L(() => e.hideActions),
			hover: /* @__PURE__ */ L(() => e.hover),
			readonly: /* @__PURE__ */ L(() => e.readonly),
			ripple: /* @__PURE__ */ L(() => e.ripple),
			static: /* @__PURE__ */ L(() => e.static)
		} }), uh(() => K(e.tag, {
			class: j([
				"v-expansion-panels",
				{
					"v-expansion-panels--flat": e.flat,
					"v-expansion-panels--tile": e.tile,
					"v-expansion-panels--no-divider": e.noDivider || !!e.gap
				},
				i.value,
				s.value,
				l.value,
				e.class
			]),
			style: A([
				c.value,
				{
					"--v-expansion-panels-inner-radius": Z(o.value),
					gap: e.gap ? Z(e.gap) : void 0
				},
				e.style
			])
		}, { default: () => [t.default?.({
			prev: r,
			next: n
		})] })), {
			next: n,
			prev: r
		};
	}
}), OE = Q({
	scrollable: Boolean,
	...Fm(),
	...ev(),
	...F_({ tag: "main" })
}, "VMain"), kE = $()({
	name: "VMain",
	props: OE(),
	setup(e, { slots: t }) {
		let { dimensionStyles: n } = tv(e), { mainStyles: r } = w_(), { ssrBootStyles: i } = Fv();
		return uh(() => K(e.tag, {
			class: j([
				"v-main",
				{ "v-main--scrollable": e.scrollable },
				e.class
			]),
			style: A([
				r.value,
				i.value,
				n.value,
				e.style
			])
		}, { default: () => [e.scrollable ? G("div", { class: "v-main__scroller" }, [t.default?.()]) : t.default?.()] })), {};
	}
});
// node_modules/vuetify/lib/components/VNavigationDrawer/sticky.js
function AE({ rootEl: e, isSticky: t, layoutItemStyles: n }) {
	let r = /* @__PURE__ */ P(!1), i = /* @__PURE__ */ P(0), a = X(() => {
		let e = /* @__PURE__ */ Hu(r.value) ? "top" : r.value;
		return [t.value ? {
			top: "auto",
			bottom: "auto",
			height: void 0
		} : void 0, r.value ? { [e]: Z(i.value) } : { top: n.value.top }];
	});
	Qi(() => {
		z(t, (e) => {
			e ? window.addEventListener("scroll", s, { passive: !0 }) : window.removeEventListener("scroll", s);
		}, { immediate: !0 });
	}), ta(() => {
		window.removeEventListener("scroll", s);
	});
	let o = 0;
	function s() {
		let t = o > window.scrollY ? "up" : "down", a = e.value.getBoundingClientRect(), s = parseFloat(n.value.top ?? 0), c = window.scrollY - Math.max(0, i.value - s), l = a.height + Math.max(i.value, s) - window.scrollY - window.innerHeight, u = parseFloat(getComputedStyle(e.value).getPropertyValue("--v-body-scroll-y")) || 0;
		a.height < window.innerHeight - s ? (r.value = "top", i.value = s) : t === "up" && r.value === "bottom" || t === "down" && r.value === "top" ? (i.value = window.scrollY + a.top - u, r.value = !0) : t === "down" && l <= 0 ? (i.value = 0, r.value = "bottom") : t === "up" && c <= 0 && (u ? r.value !== "top" && (i.value = -c + u + s, r.value = "top") : (i.value = a.top + c, r.value = "top")), o = window.scrollY;
	}
	return {
		isStuck: r,
		stickyStyles: a
	};
}
// node_modules/vuetify/lib/composables/touch.js
var jE = 100, ME = 20;
function NE(e) {
	return (e < 0 ? -1 : 1) * Math.sqrt(Math.abs(e)) * 1.41421356237;
}
function PE(e) {
	if (e.length < 2) return 0;
	if (e.length === 2) return e[1].t === e[0].t ? 0 : (e[1].d - e[0].d) / (e[1].t - e[0].t);
	let t = 0;
	for (let n = e.length - 1; n > 0; n--) {
		if (e[n].t === e[n - 1].t) continue;
		let r = NE(t), i = (e[n].d - e[n - 1].d) / (e[n].t - e[n - 1].t);
		t += (i - r) * Math.abs(i), n === e.length - 1 && (t *= .5);
	}
	return NE(t) * 1e3;
}
function FE() {
	let e = {};
	function t(t) {
		Array.from(t.changedTouches).forEach((n) => {
			(e[n.identifier] ?? (e[n.identifier] = new ap(ME))).push([t.timeStamp, n]);
		});
	}
	function n(t) {
		Array.from(t.changedTouches).forEach((t) => {
			delete e[t.identifier];
		});
	}
	function r(t) {
		let n = e[t]?.values().reverse();
		if (!n) throw Error(`No samples for touch id ${t}`);
		let r = n[0], i = [], a = [];
		for (let e of n) {
			if (r[0] - e[0] > jE) break;
			i.push({
				t: e[0],
				d: e[1].clientX
			}), a.push({
				t: e[0],
				d: e[1].clientY
			});
		}
		return {
			x: PE(i),
			y: PE(a),
			get direction() {
				let { x: e, y: t } = this, [n, r] = [Math.abs(e), Math.abs(t)];
				return n > r && e >= 0 ? "right" : n > r && e <= 0 ? "left" : r > n && t >= 0 ? "down" : r > n && t <= 0 ? "up" : IE();
			}
		};
	}
	return {
		addMovement: t,
		endTouch: n,
		getVelocity: r
	};
}
function IE() {
	throw Error();
}
// node_modules/vuetify/lib/components/VNavigationDrawer/touch.js
function LE({ el: e, isActive: t, isTemporary: n, width: r, touchless: i, position: a }) {
	Qi(() => {
		window.addEventListener("touchstart", _, { passive: !0 }), window.addEventListener("touchmove", v, { passive: !1 }), window.addEventListener("touchend", y, { passive: !0 });
	}), ta(() => {
		window.removeEventListener("touchstart", _), window.removeEventListener("touchmove", v), window.removeEventListener("touchend", y);
	});
	let o = X(() => ["left", "right"].includes(a.value)), { addMovement: s, endTouch: c, getVelocity: l } = FE(), u = !1, d = /* @__PURE__ */ P(!1), f = /* @__PURE__ */ P(0), p = /* @__PURE__ */ P(0), m;
	function h(e, t) {
		return (a.value === "left" ? e : a.value === "right" ? document.documentElement.clientWidth - e : a.value === "top" ? e : a.value === "bottom" ? document.documentElement.clientHeight - e : RE()) - (t ? r.value : 0);
	}
	function g(e, t = !0) {
		let n = a.value === "left" ? (e - p.value) / r.value : a.value === "right" ? (document.documentElement.clientWidth - e - p.value) / r.value : a.value === "top" ? (e - p.value) / r.value : a.value === "bottom" ? (document.documentElement.clientHeight - e - p.value) / r.value : RE();
		return t ? Yf(n) : n;
	}
	function _(e) {
		if (i.value) return;
		let l = e.changedTouches[0].clientX, d = e.changedTouches[0].clientY, _ = a.value === "left" ? l < 25 : a.value === "right" ? l > document.documentElement.clientWidth - 25 : a.value === "top" ? d < 25 : a.value === "bottom" ? d > document.documentElement.clientHeight - 25 : RE(), v = t.value && (a.value === "left" ? l < r.value : a.value === "right" ? l > document.documentElement.clientWidth - r.value : a.value === "top" ? d < r.value : a.value === "bottom" ? d > document.documentElement.clientHeight - r.value : RE());
		(_ || v || t.value && n.value) && (m = [l, d], p.value = h(o.value ? l : d, t.value), f.value = g(o.value ? l : d), u = p.value > -20 && p.value < 80, c(e), s(e));
	}
	function v(e) {
		let t = e.changedTouches[0].clientX, n = e.changedTouches[0].clientY;
		if (u) {
			if (!e.cancelable) {
				u = !1;
				return;
			}
			let r = Math.abs(t - m[0]), i = Math.abs(n - m[1]);
			(o.value ? r > i && r > 3 : i > r && i > 3) ? (d.value = !0, u = !1) : (o.value ? i : r) > 3 && (u = !1);
		}
		if (!d.value) return;
		e.preventDefault(), s(e);
		let r = g(o.value ? t : n, !1);
		f.value = Math.max(0, Math.min(1, r)), r > 1 ? p.value = h(o.value ? t : n, !0) : r < 0 && (p.value = h(o.value ? t : n, !1));
	}
	function y(e) {
		if (u = !1, !d.value) return;
		s(e), d.value = !1;
		let n = l(e.changedTouches[0].identifier), r = Math.abs(n.x), i = Math.abs(n.y);
		t.value = (o.value ? r > i && r > 400 : i > r && i > 3) ? n.direction === ({
			left: "right",
			right: "left",
			top: "down",
			bottom: "up"
		}[a.value] || RE()) : f.value > .5;
	}
	let b = X(() => d.value ? {
		transform: a.value === "left" ? `translateX(calc(-100% + ${f.value * r.value}px))` : a.value === "right" ? `translateX(calc(100% - ${f.value * r.value}px))` : a.value === "top" ? `translateY(calc(-100% + ${f.value * r.value}px))` : a.value === "bottom" ? `translateY(calc(100% - ${f.value * r.value}px))` : RE(),
		transition: "none"
	} : void 0);
	return Ch(d, () => {
		let t = e.value?.style.transform ?? null, n = e.value?.style.transition ?? null;
		wr(() => {
			e.value?.style.setProperty("transform", b.value?.transform || "none"), e.value?.style.setProperty("transition", b.value?.transition || null);
		}), Fe(() => {
			e.value?.style.setProperty("transform", t), e.value?.style.setProperty("transition", n);
		});
	}), {
		isDragging: d,
		dragProgress: f,
		dragStyles: b
	};
}
function RE() {
	throw Error();
}
// node_modules/vuetify/lib/components/VNavigationDrawer/VNavigationDrawer.js
var zE = [
	"start",
	"end",
	"left",
	"right",
	"top",
	"bottom"
], BE = Q({
	color: String,
	disableResizeWatcher: Boolean,
	disableRouteWatcher: Boolean,
	expanded: Boolean,
	expandOnHover: Boolean,
	floating: Boolean,
	modal: Boolean,
	modelValue: {
		type: Boolean,
		default: null
	},
	permanent: Boolean,
	rail: {
		type: Boolean,
		default: null
	},
	railWidth: {
		type: [Number, String],
		default: 56
	},
	scrim: {
		type: [Boolean, String],
		default: !0
	},
	image: String,
	temporary: Boolean,
	persistent: Boolean,
	touchless: Boolean,
	width: {
		type: [Number, String],
		default: 256
	},
	location: {
		type: String,
		default: "start",
		validator: (e) => zE.includes(e)
	},
	sticky: Boolean,
	...Cv(),
	...Fm(),
	...DS(),
	...qg({ mobile: null }),
	...Tv(),
	...C_(),
	...mv(),
	...Hf(RS(), ["disableInitialFocus"]),
	...F_({ tag: "nav" }),
	...a_()
}, "VNavigationDrawer"), VE = $()({
	name: "VNavigationDrawer",
	props: BE(),
	emits: {
		"update:modelValue": (e) => !0,
		"update:rail": (e) => !0,
		"update:expanded": (e) => !0
	},
	setup(e, { attrs: t, emit: n, slots: r }) {
		let { isRtl: i } = Hh(), { themeClasses: a } = __(e), { borderClasses: o } = wv(e), { backgroundColorClasses: s, backgroundColorStyles: c } = sv(() => e.color), { elevationClasses: l } = Ev(e), { displayClasses: u, mobile: d } = Jg(e), { roundedClasses: f, roundedStyles: p } = hv(e), m = jy(), h = wh(e, "modelValue", null, (e) => !!e), { ssrBootStyles: g } = Fv(), { scopeId: _ } = qS(), v = /* @__PURE__ */ N(), y = /* @__PURE__ */ P(!1), b = wh(e, "expanded"), { runOpenDelay: x, runCloseDelay: S } = OS(e, (t) => {
			y.value = t, e.expandOnHover && (b.value = t);
		}), { layoutRect: C } = w_(), w = X(() => Ap(e.location, i.value)), T = X(() => w.value === "top" || w.value === "bottom"), E = X(() => (T.value ? C.value?.height : C.value?.width) ?? 0), D = X(() => e.rail && !b.value ? e.railWidth : e.width), ee = X(() => Pf(D.value, E.value)), te = /* @__PURE__ */ L(() => e.persistent), ne = X(() => !e.permanent && (d.value || e.temporary)), O = X(() => e.sticky && !ne.value && w.value !== "bottom");
		US(e, {
			isActive: h,
			localTop: ne,
			contentEl: v
		}), Ch(() => e.expandOnHover && e.rail != null, () => {
			z(b, (e) => n("update:rail", !e));
		}), Ch(() => !e.disableResizeWatcher, () => {
			z(ne, (t) => !e.permanent && Zn(() => h.value = !t));
		}), Ch(() => !e.disableRouteWatcher && !!m, () => {
			z(m.currentRoute, () => ne.value && (h.value = !1));
		}), z(() => e.permanent, (e) => {
			e && (h.value = !0);
		}), e.modelValue == null && !ne.value && (h.value = e.permanent || !d.value);
		let { isDragging: re, dragProgress: k } = LE({
			el: v,
			isActive: h,
			isTemporary: ne,
			width: ee,
			touchless: /* @__PURE__ */ L(() => e.touchless),
			position: w
		}), ie = X(() => {
			let t = ne.value ? 0 : e.rail ? e.railWidth : e.width;
			return re.value ? Pf(t, E.value) * k.value : t;
		}), { layoutItemStyles: ae, layoutItemScrimStyles: oe } = T_({
			id: e.name,
			order: X(() => parseInt(e.order, 10)),
			position: w,
			layoutSize: ie,
			elementSize: D,
			active: /* @__PURE__ */ $t(h),
			disableTransitions: /* @__PURE__ */ L(() => re.value),
			absolute: X(() => e.absolute || O.value && !/* @__PURE__ */ Bu(se.value))
		}), { isStuck: se, stickyStyles: ce } = AE({
			rootEl: v,
			isSticky: O,
			layoutItemStyles: ae
		}), le = sv(() => /* @__PURE__ */ Bu(e.scrim) ? e.scrim : null), ue = X(() => !!e.scrim && (ne.value ? re.value || h.value : e.modal && h.value && !!e.rail && b.value)), de = X(() => ({
			...re.value ? {
				opacity: `calc(var(--v-navigation-drawer-scrim-opacity, 0.2) * ${k.value})`,
				transition: "none"
			} : void 0,
			...oe.value
		}));
		return Um({ VList: { bgColor: "transparent" } }), uh(() => {
			let n = r.image || e.image;
			return G(V, null, [K(e.tag, Y({
				ref: v,
				onMouseenter: x,
				onMouseleave: S,
				class: [
					"v-navigation-drawer",
					`v-navigation-drawer--${w.value}`,
					{
						"v-navigation-drawer--expand-on-hover": e.expandOnHover,
						"v-navigation-drawer--expanded": b.value,
						"v-navigation-drawer--floating": e.floating,
						"v-navigation-drawer--is-hovering": y.value,
						"v-navigation-drawer--rail": e.rail,
						"v-navigation-drawer--temporary": ne.value,
						"v-navigation-drawer--persistent": te.value,
						"v-navigation-drawer--active": h.value,
						"v-navigation-drawer--sticky": O.value
					},
					a.value,
					s.value,
					o.value,
					u.value,
					l.value,
					f.value,
					e.class
				],
				style: [
					c.value,
					ae.value,
					g.value,
					ce.value,
					p.value,
					e.style
				],
				inert: !h.value
			}, _, t), { default: () => [
				n && G("div", {
					key: "image",
					class: "v-navigation-drawer__img"
				}, [r.image ? K($_, {
					key: "image-defaults",
					disabled: !e.image,
					defaults: { VImg: {
						alt: "",
						cover: !0,
						height: "inherit",
						src: e.image
					} }
				}, r.image) : K(Sv, {
					key: "image-img",
					alt: "",
					cover: !0,
					height: "inherit",
					src: e.image
				}, null)]),
				r.prepend && G("div", { class: "v-navigation-drawer__prepend" }, [r.prepend?.()]),
				G("div", { class: "v-navigation-drawer__content" }, [r.default?.()]),
				r.append && G("div", { class: "v-navigation-drawer__append" }, [r.append?.()])
			] }), K(wc, {
				name: "fade-transition",
				appear: !0
			}, { default: () => [ue.value && G("div", Y({
				class: ["v-navigation-drawer__scrim", le.backgroundColorClasses.value],
				style: [de.value, le.backgroundColorStyles.value],
				onClick: () => {
					te.value || (ne.value ? h.value = !1 : b.value = !1);
				}
			}, _), null)] })]);
		}), { isStuck: se };
	}
}), HE = Symbol.for("vuetify:v-snackbar-queue");
function UE(e, t) {
	let n = br(HE, null);
	if (!n) return null;
	let r = oi();
	n.register(r), ta(() => n.unregister(r)), z(e, (e) => !e && n.unregister(r), { flush: "sync" });
	let { width: i, height: a } = lf(t);
	return z([i, a], ([e, t]) => {
		e && n.setSize(r, t, e);
	}), {
		id: r,
		offset: X(() => n.getOffset(r))
	};
}
// node_modules/vuetify/lib/components/VSnackbar/VSnackbar.js
function WE(e) {
	let t = /* @__PURE__ */ P(e()), n = -1;
	function r() {
		clearInterval(n);
	}
	function i() {
		r(), Zn(() => t.value = e());
	}
	function a(i) {
		let a = i ? getComputedStyle(i) : { transitionDuration: .2 }, o = parseFloat(a.transitionDuration) * 1e3 || 200;
		if (r(), t.value <= 0) return;
		let s = performance.now();
		n = window.setInterval(() => {
			let n = performance.now() - s + o;
			t.value = Math.max(e() - n, 0), t.value <= 0 && r();
		}, o);
	}
	return Fe(r), {
		clear: r,
		time: t,
		start: a,
		reset: i
	};
}
var GE = Q({
	collapsed: Object,
	loading: Boolean,
	prependAvatar: String,
	prependIcon: fh,
	queueGap: Number,
	queueIndex: Number,
	title: String,
	text: String,
	reverseTimer: Boolean,
	timer: {
		type: [Boolean, String],
		default: !1
	},
	timerColor: String,
	timeout: {
		type: [Number, String],
		default: 5e3
	},
	vertical: Boolean,
	...Ov({ location: "bottom center" }),
	...Oy(),
	...mv(),
	...Kv(),
	...a_(),
	...Hf(oC({
		closeOnBack: !1,
		locationStrategy: null,
		transition: "v-snackbar-transition"
	}), [
		"contextMenu",
		"persistent",
		"noClickAnimation",
		"offset",
		"retainFocus",
		"captureFocus",
		"disableInitialFocus",
		"location",
		"scrim",
		"scrollStrategy",
		"stickToTarget",
		"viewportMargin"
	])
}, "VSnackbar"), KE = $()({
	name: "VSnackbar",
	props: GE(),
	emits: {
		"update:modelValue": (e) => !0,
		"click:outside": (e) => !0,
		afterEnter: () => !0,
		afterLeave: () => !0
	},
	setup(e, { emit: t, slots: n }) {
		let r = wh(e, "modelValue"), { positionClasses: i } = ky(e), { scopeId: a } = qS(), { themeClasses: o } = __(e), { colorClasses: s, colorStyles: c, variantClasses: l } = qv(e), { roundedClasses: u, roundedStyles: d } = hv(e), f = WE(() => Number(e.timeout)), p = /* @__PURE__ */ N(), m = UE(r, () => p.value?.contentEl), h, g = /* @__PURE__ */ N(), _ = /* @__PURE__ */ P(!1), v = /* @__PURE__ */ P(!1), y = /* @__PURE__ */ P(0), b = /* @__PURE__ */ N(), x = br(y_, void 0);
		Ch(() => !!x, () => {
			let e = w_();
			wr(() => {
				b.value = e.mainStyles.value;
			});
		}), z(r, C), z(() => e.timeout, C), Qi(() => {
			r.value && C();
		});
		let S = -1;
		function C() {
			f.clear(), window.clearTimeout(S);
			let t = Number(e.timeout);
			if (!r.value || t === -1) return;
			f.reset();
			let n = If(g.value);
			Zn(() => f.start(n)), S = window.setTimeout(() => {
				r.value = !1;
			}, t);
		}
		function w() {
			f.reset(), window.clearTimeout(S);
		}
		function T() {
			_.value = !0, w();
		}
		function E() {
			_.value = !1, v.value || C();
		}
		function D() {
			v.value = !0, w();
		}
		function ee(e) {
			(p.value?.contentEl)?.contains(e.relatedTarget) || (v.value = !1, _.value || C());
		}
		function te(e) {
			y.value = e.touches[0].clientY;
		}
		function ne(e) {
			Math.abs(y.value - e.changedTouches[0].clientY) > 50 && (r.value = !1);
		}
		function O() {
			_.value && E(), v.value = !1, t("afterLeave");
		}
		let re = X(() => e.location.split(" ").reduce((e, t) => (e[`v-snackbar--${t}`] = !0, e), {})), k = X(() => {
			let [t, n] = e.location.split(" ");
			return t === "bottom" || ["left", "right"].includes(t) && n === "end" ? -1 : 1;
		}), ie = X(() => e.collapsed ? {
			"--v-snackbar-collapsed-height": Z(e.collapsed.height),
			"--v-snackbar-collapsed-width": Z(e.collapsed.width)
		} : null), ae = X(() => {
			if (m) return m.offset.value === null ? h : h = Z(m.offset.value);
		}), oe = X(() => {
			if (!/* @__PURE__ */ Bu(e.transition) || !e.transition.endsWith("-auto")) return e.transition;
			let t = e.transition.replace("-auto", ""), [n, r] = e.location.split(" ");
			return `${t}-${[
				"start",
				"end",
				"left",
				"right"
			].includes(r) || ["left", "right"].includes(n) ? "x" : "y"}${["end", "right"].includes(r) || !["start", "left"].includes(r) && ["bottom", "right"].includes(n) ? "-reverse" : ""}-transition`;
		});
		return uh(() => {
			let m = sC.filterProps({
				...e,
				location: e.location,
				locationStrategy: e.locationStrategy ?? _p
			}), h = !!(e.prependAvatar || e.prependIcon), v = !!(h || e.loading || n.prepend), y = !!(n.default || n.text || n.title || e.text || e.title);
			return K(sC, Y({
				ref: p,
				class: [
					"v-snackbar",
					{
						"v-snackbar--active": r.value,
						"v-snackbar--collapsed": !!e.collapsed,
						"v-snackbar--timer": !!e.timer,
						"v-snackbar--vertical": e.vertical
					},
					re.value,
					i.value,
					e.class
				],
				style: [
					b.value,
					{
						"--v-snackbar-offset": ae.value,
						"--v-snackbar-gap": Z(e.queueGap),
						"--v-snackbar-index": e.queueIndex,
						"--v-snackbar-direction": k.value
					},
					ie.value,
					e.style
				]
			}, m, {
				transition: oe.value,
				modelValue: r.value,
				"onUpdate:modelValue": (e) => r.value = e,
				"onClick:outside": (e) => t("click:outside", e),
				onAfterEnter: () => t("afterEnter"),
				contentProps: Y({
					class: [
						"v-snackbar__wrapper",
						o.value,
						s.value,
						u.value,
						l.value
					],
					style: [c.value, d.value],
					onPointerenter: T,
					onPointerleave: E,
					onFocusin: D,
					onFocusout: ee
				}, m.contentProps),
				persistent: !0,
				noClickAnimation: !0,
				scrim: !1,
				scrollStrategy: "none",
				onTouchstartPassive: te,
				onTouchend: ne,
				onAfterLeave: O
			}, a), {
				default: () => [
					Gv(!1, "v-snackbar"),
					n.header && G("div", { class: "v-snackbar__header" }, [n.header?.()]),
					e.timer && Number(e.timeout) > 0 && !_.value && G("div", {
						key: "timer",
						class: j(["v-snackbar__timer", `v-snackbar__timer--${e.timer === "bottom" ? "bottom" : "top"}`])
					}, [K(Cy, {
						ref: g,
						color: e.timerColor ?? "info",
						max: e.timeout,
						modelValue: e.reverseTimer ? Number(e.timeout) - f.time.value : f.time.value
					}, null)]),
					v && K($_, {
						key: "prepend-defaults",
						disabled: !h && !e.loading,
						defaults: {
							VAvatar: { image: e.prependAvatar },
							VIcon: { icon: e.prependIcon },
							VProgressCircular: {
								indeterminate: !0,
								size: 24,
								width: 3
							}
						}
					}, { default: () => [G("div", { class: "v-snackbar__prepend" }, [n.prepend ? n.prepend() : G(V, null, [
						e.loading && K(vy, null, null),
						!e.loading && e.prependAvatar && K(yb, null, null),
						!e.loading && e.prependIcon && K(sy, null, null)
					])])] }),
					y && G("div", {
						key: "content",
						class: "v-snackbar__content",
						role: "status",
						"aria-live": "polite"
					}, [
						n.title?.() ?? (e.title ? G("div", {
							class: "v-snackbar__title",
							key: "title"
						}, [e.title]) : ""),
						n.text?.() ?? e.text,
						n.default?.()
					]),
					n.actions && K($_, { defaults: { VBtn: {
						variant: "text",
						ripple: !1,
						slim: !0
					} } }, { default: () => [G("div", { class: "v-snackbar__actions" }, [n.actions({ isActive: r })])] })
				],
				activator: n.activator
			});
		}), Ab({}, p);
	}
}), qE = Q({
	inset: {
		type: [Boolean, String],
		default: !1
	},
	flat: Boolean,
	thumbColor: String,
	loading: {
		type: [Boolean, String],
		default: !1
	},
	...Hf(Hb(), ["glow"]),
	...Tb(),
	...Hv()
}, "VSwitch"), JE = [
	"x-small",
	"small",
	"default",
	"large",
	"x-large"
], YE = {
	"x-small": 11,
	small: 14,
	default: 16,
	large: 18,
	"x-large": 22
}, XE = $()({
	name: "VSwitch",
	inheritAttrs: !1,
	props: qE(),
	emits: {
		"update:focused": (e) => !0,
		"update:modelValue": (e) => !0,
		"update:indeterminate": (e) => !0
	},
	setup(e, { attrs: t, slots: n }) {
		let r = wh(e, "indeterminate"), i = wh(e, "modelValue"), { loaderClasses: a } = Ty(e), { isFocused: o, focus: s, blur: c } = Lb(e), { backgroundColorClasses: l, backgroundColorStyles: u } = sv(() => e.thumbColor), d = /* @__PURE__ */ P(), f = /* @__PURE__ */ P(), p = Ef && window.matchMedia("(forced-colors: active)").matches, m = /* @__PURE__ */ L(() => /* @__PURE__ */ Bu(e.loading) && e.loading !== "" ? e.loading : e.color), h = oi(), g = /* @__PURE__ */ L(() => e.id || `switch-${h}`), _ = /* @__PURE__ */ L(() => JE.includes(e.size)), v = /* @__PURE__ */ L(() => _.value ? YE[e.size] : Math.round(16 * Number(e.size) / 32));
		function y() {
			r.value &&= !1;
		}
		function b(e) {
			e.stopPropagation(), e.preventDefault(), d.value?.input?.click();
		}
		return uh(() => {
			let [h, x] = Kf(t), S = Ub.filterProps(e), C = Db.filterProps(e), w = ["material", "square"].includes(String(e.inset)), T = !p && !!e.thumbColor;
			return K(Ub, Y({
				ref: f,
				class: [
					"v-switch",
					{ "v-switch--flat": e.flat },
					{ "v-switch--inset": !!e.inset },
					{ "v-switch--inset-material": w },
					{ "v-switch--inset-square": e.inset === "square" },
					{ "v-switch--indeterminate": r.value },
					_.value ? `v-switch--size-${e.size}` : void 0,
					a.value,
					e.class
				]
			}, h, S, {
				modelValue: i.value,
				"onUpdate:modelValue": (e) => i.value = e,
				id: g.value,
				focused: o.value,
				style: [{ "--v-switch-scale": _.value ? void 0 : Number(e.size) / 32 }, e.style]
			}), {
				...n,
				default: ({ id: t, messagesId: a, isDisabled: o, isReadonly: f, isValid: h }) => {
					let g = {
						model: i,
						isValid: h
					};
					return K(Db, Y({ ref: d }, C, {
						modelValue: i.value,
						"onUpdate:modelValue": [(e) => i.value = e, y],
						id: t.value,
						"aria-describedby": a.value,
						type: "checkbox",
						indeterminate: r.value,
						disabled: o.value,
						readonly: f.value,
						onFocus: s,
						onBlur: c
					}, x), {
						...n,
						default: ({ backgroundColorClasses: e, backgroundColorStyles: t }) => G("div", {
							class: j(["v-switch__track", p ? void 0 : e.value]),
							style: A(t.value),
							onClick: b
						}, [n["track-true"] && G("div", {
							key: "prepend",
							class: "v-switch__track-true"
						}, [n["track-true"](g)]), n["track-false"] && G("div", {
							key: "append",
							class: "v-switch__track-false"
						}, [n["track-false"](g)])]),
						input: ({ inputNode: t, icon: r, model: i, backgroundColorClasses: a, backgroundColorStyles: o, textColorClasses: s, textColorStyles: c }) => G(V, null, [t, G("div", {
							class: j([
								"v-switch__thumb",
								{ "v-switch__thumb--filled": r || e.loading },
								p ? void 0 : T && i.value ? l.value : w ? a.value : e.inset ? void 0 : a.value
							]),
							style: A([T && i.value ? u.value : w ? a.value.length || o.value.backgroundColor ? { backgroundColor: "currentColor" } : void 0 : e.inset ? void 0 : o.value])
						}, [n.thumb ? K($_, { defaults: { VIcon: {
							icon: r,
							size: w ? v.value : "x-small"
						} } }, { default: () => [n.thumb({
							...g,
							icon: r
						})] }) : K(J_, null, { default: () => [e.loading ? K(Ey, {
							name: "v-switch",
							active: !0,
							color: h.value === !1 ? void 0 : m.value
						}, { default: (e) => n.loader ? n.loader(e) : K(vy, {
							active: e.isActive,
							color: e.color,
							indeterminate: !0,
							size: v.value,
							width: "2"
						}, null) }) : r && K(sy, {
							key: String(r),
							class: j(w ? s.value : void 0),
							style: A(w ? c.value : void 0),
							icon: r,
							size: w ? v.value : "x-small"
						}, null)] })])])
					});
				}
			});
		}), Ab({ isFocused: o }, d, f);
	}
}), ZE = Symbol.for("vuetify:v-tabs"), QE = Q({
	fixed: Boolean,
	sliderColor: String,
	sliderVariant: {
		type: String,
		default: "secondary"
	},
	sliderTransition: String,
	sliderTransitionDuration: [String, Number],
	hideSlider: Boolean,
	inset: Boolean,
	direction: {
		type: String,
		default: "horizontal"
	},
	...Hf(ab({
		selectedClass: "v-tab--selected",
		variant: "text"
	}), [
		"active",
		"block",
		"flat",
		"location",
		"position",
		"symbol"
	])
}, "VTab"), $E = $()({
	name: "VTab",
	props: QE(),
	setup(e, { slots: t, attrs: n }) {
		let { textColorClasses: r, textColorStyles: i } = ov(() => e.sliderColor), { backgroundColorClasses: a, backgroundColorStyles: o } = sv(() => e.sliderColor), s = /* @__PURE__ */ N(), c = /* @__PURE__ */ N(), l = X(() => e.direction === "horizontal"), u = X(() => s.value?.group?.isSelected.value ?? !1);
		function d(e, t) {
			return { opacity: [0, 1] };
		}
		function f(t, n) {
			return e.direction === "vertical" ? { transform: ["scaleY(0)", "scaleY(1)"] } : { transform: ["scaleX(0)", "scaleX(1)"] };
		}
		function p(e, t) {
			let n = t.getBoundingClientRect(), r = e.getBoundingClientRect(), i = l.value ? "x" : "y", a = l.value ? "X" : "Y", o = l.value ? "right" : "bottom", s = l.value ? "width" : "height", c = n[i] > r[i] ? n[o] - r[o] : n[i] - r[i], u = Math.sign(c) > 0 ? l.value ? "right" : "bottom" : Math.sign(c) < 0 ? l.value ? "left" : "top" : "center", d = (Math.abs(c) + (Math.sign(c) < 0 ? n[s] : r[s])) / Math.max(n[s], r[s]) || 0, f = n[s] / r[s] || 0, p = 1.5;
			return {
				transform: [
					`translate${a}(${c}px) scale${a}(${f})`,
					`translate${a}(${c / p}px) scale${a}(${(d - 1) / p + 1})`,
					"none"
				],
				transformOrigin: [
					,
					,
					,
				].fill(u)
			};
		}
		function m({ value: t }) {
			if (t) {
				let t = s.value?.$el.parentElement?.querySelector(".v-tab--selected .v-tab__slider"), n = c.value;
				if (!t || !n) return;
				let r = getComputedStyle(t).backgroundColor, i = {
					fade: d,
					grow: f,
					shift: p
				}[e.sliderTransition ?? "shift"] ?? p, a = Number(e.sliderTransitionDuration) || ({
					fade: 400,
					grow: 350,
					shift: 225
				}[e.sliderTransition ?? "shift"] ?? 225);
				Bp(n, {
					backgroundColor: [r, r],
					...i(n, t)
				}, {
					duration: a,
					easing: eh
				});
			}
		}
		return uh(() => {
			let l = ob.filterProps(e);
			return K(ob, Y({
				symbol: ZE,
				ref: s,
				class: [
					"v-tab",
					e.sliderVariant === "primary" && !e.inset && "v-tab--slider-primary",
					e.class,
					u.value && e.inset ? a.value : []
				],
				style: [
					e.style,
					u.value && e.inset ? o.value : [],
					{ backgroundColor: u.value && e.inset ? "transparent !important" : void 0 }
				],
				tabindex: u.value ? 0 : -1,
				role: "tab",
				"aria-selected": String(u.value),
				active: !1
			}, l, n, {
				block: e.fixed,
				maxWidth: e.fixed ? 300 : void 0,
				"onGroup:selected": m
			}), {
				...t,
				default: () => G(V, null, [t.default?.() ?? e.text, !e.hideSlider && G("div", {
					ref: c,
					class: j(["v-tab__slider", e.inset ? a.value : r.value]),
					style: A([i.value, e.inset ? o.value : r.value])
				}, null)])
			});
		}), Ab({}, s);
	}
}), eD = Q({ ...Hf(Ow(), [
	"continuous",
	"nextIcon",
	"prevIcon",
	"showArrows",
	"touch",
	"mandatory"
]) }, "VTabsWindow"), tD = $()({
	name: "VTabsWindow",
	props: eD(),
	emits: { "update:modelValue": (e) => !0 },
	setup(e, { slots: t }) {
		let n = br(ZE, null), r = wh(e, "modelValue"), i = X({
			get() {
				return r.value != null || !n ? r.value : n.items.value.find((e) => n.selected.value.includes(e.id))?.value;
			},
			set(e) {
				r.value = e;
			}
		});
		return uh(() => K(kw, Y({ _as: "VTabsWindow" }, kw.filterProps(e), {
			modelValue: i.value,
			"onUpdate:modelValue": (e) => i.value = e,
			class: ["v-tabs-window", e.class],
			style: e.style,
			mandatory: !1,
			touch: !1
		}), t)), {};
	}
}), nD = Q({ ...Aw() }, "VTabsWindowItem"), rD = $()({
	name: "VTabsWindowItem",
	props: nD(),
	setup(e, { slots: t }) {
		return uh(() => K(jw, Y({ _as: "VTabsWindowItem" }, jw.filterProps(e), {
			class: ["v-tabs-window-item", e.class],
			style: e.style
		}), t)), {};
	}
});
// node_modules/vuetify/lib/components/VTabs/VTabs.js
function iD(e) {
	return e ? e.map((e) => /* @__PURE__ */ Uu(e) ? e : {
		text: e,
		value: e
	}) : [];
}
var aD = Q({
	alignTabs: {
		type: String,
		default: "start"
	},
	color: String,
	fixedTabs: Boolean,
	items: {
		type: Array,
		default: () => []
	},
	stacked: Boolean,
	bgColor: String,
	grow: Boolean,
	height: {
		type: [Number, String],
		default: void 0
	},
	hideSlider: Boolean,
	inset: Boolean,
	insetPadding: [String, Number],
	insetRadius: [String, Number],
	sliderColor: String,
	...Bf(QE(), [
		"spaced",
		"sliderTransition",
		"sliderTransitionDuration",
		"sliderVariant"
	]),
	...Qb({
		mandatory: "force",
		selectedClass: "v-tab-item--selected"
	}),
	...zv(),
	...F_()
}, "VTabs"), oD = $()({
	name: "VTabs",
	props: aD(),
	emits: { "update:modelValue": (e) => !0 },
	setup(e, { attrs: t, slots: n }) {
		let r = wh(e, "modelValue"), i = X(() => iD(e.items)), { densityClasses: a } = Bv(e), { backgroundColorClasses: o, backgroundColorStyles: s } = sv(() => e.bgColor), { scopeId: c } = qS();
		return Um({ VTab: {
			color: /* @__PURE__ */ L(e, "color"),
			direction: /* @__PURE__ */ L(e, "direction"),
			stacked: /* @__PURE__ */ L(e, "stacked"),
			fixed: /* @__PURE__ */ L(e, "fixedTabs"),
			inset: /* @__PURE__ */ L(e, "inset"),
			sliderColor: /* @__PURE__ */ L(e, "sliderColor"),
			sliderVariant: /* @__PURE__ */ L(e, "sliderVariant"),
			sliderTransition: /* @__PURE__ */ L(e, "sliderTransition"),
			sliderTransitionDuration: /* @__PURE__ */ L(e, "sliderTransitionDuration"),
			hideSlider: /* @__PURE__ */ L(e, "hideSlider")
		} }), uh(() => {
			let l = $b.filterProps(e), u = !!(n.window || e.items.length > 0);
			return G(V, null, [K($b, Y(l, {
				modelValue: r.value,
				"onUpdate:modelValue": (e) => r.value = e,
				class: [
					"v-tabs",
					`v-tabs--${e.direction}`,
					`v-tabs--align-tabs-${e.alignTabs}`,
					{
						"v-tabs--fixed-tabs": e.fixedTabs,
						"v-tabs--grow": e.grow,
						"v-tabs--inset": e.inset,
						"v-tabs--stacked": e.stacked
					},
					a.value,
					o.value,
					e.class
				],
				style: [
					{
						"--v-tabs-height": Z(e.height),
						"--v-tabs-inset-padding": e.inset ? Z(e.insetPadding) : void 0,
						"--v-tabs-inset-radius": e.inset ? Z(e.insetRadius) : void 0
					},
					s.value,
					e.style
				],
				role: "tablist",
				symbol: ZE
			}, c, t), {
				default: n.default ?? (() => i.value.map((t) => n.tab?.({ item: t }) ?? K($E, Y(t, {
					key: t.text,
					value: t.value,
					spaced: e.spaced
				}), { default: n[`tab.${t.value}`] ? () => n[`tab.${t.value}`]?.({ item: t }) : void 0 }))),
				prev: n.prev,
				next: n.next
			}), u && K(tD, Y({
				modelValue: r.value,
				"onUpdate:modelValue": (e) => r.value = e,
				key: "tabs-window"
			}, c), { default: () => [i.value.map((e) => n.item?.({ item: e }) ?? K(rD, { value: e.value }, { default: () => n[`item.${e.value}`]?.({ item: e }) })), n.window?.()] })]);
		}), {};
	}
}), sD = Q({
	autoGrow: Boolean,
	autofocus: Boolean,
	counter: {
		type: [
			Boolean,
			Number,
			String
		],
		default: void 0
	},
	counterValue: Function,
	prefix: String,
	placeholder: String,
	persistentPlaceholder: Boolean,
	persistentCounter: Boolean,
	noResize: Boolean,
	rows: {
		type: [Number, String],
		default: 5,
		validator: (e) => !isNaN(parseFloat(e))
	},
	maxHeight: {
		type: [Number, String],
		validator: (e) => !isNaN(parseFloat(e))
	},
	maxRows: {
		type: [Number, String],
		validator: (e) => !isNaN(parseFloat(e))
	},
	suffix: String,
	modelModifiers: Object,
	...yC(),
	...Hf(Hb(), ["direction"]),
	..._C()
}, "VTextarea"), cD = $()({
	name: "VTextarea",
	directives: { vIntersect: bv },
	inheritAttrs: !1,
	props: sD(),
	emits: {
		"click:control": (e) => !0,
		"mousedown:control": (e) => !0,
		"update:focused": (e) => !0,
		"update:modelValue": (e) => !0,
		"update:rows": (e) => !0
	},
	setup(e, { attrs: t, emit: n, slots: r }) {
		let i = wh(e, "modelValue"), { isFocused: a, focus: o, blur: s } = Lb(e), { onIntersect: c } = xC(e), l = X(() => /* @__PURE__ */ zu(e.counterValue) ? e.counterValue(i.value) : (i.value || "").toString().length), u = X(() => {
			if (t.maxlength) return t.maxlength;
			if (e.counter && (/* @__PURE__ */ Vu(e.counter) || /* @__PURE__ */ Bu(e.counter))) return e.counter;
		}), d = /* @__PURE__ */ N(), f = /* @__PURE__ */ N(), p = /* @__PURE__ */ P(""), m = /* @__PURE__ */ N(), h = /* @__PURE__ */ N(0), { platform: g } = Jg(), _ = bC(e), v = X(() => e.persistentPlaceholder || a.value || e.active);
		function y() {
			_.isSuppressing.value && _.update(), m.value !== pp() && m.value?.focus(), a.value || o();
		}
		function b(e) {
			y(), n("click:control", e);
		}
		function x(e) {
			n("mousedown:control", e);
		}
		function S(t) {
			t.stopPropagation(), y(), Zn(() => {
				i.value = "", dp(e["onClick:clear"], t);
			});
		}
		function C(t) {
			let n = t.target;
			if (!e.modelModifiers?.trim) {
				i.value = n.value;
				return;
			}
			let r = n.value, a = n.selectionStart, o = n.selectionEnd;
			i.value = r, Zn(() => {
				let e = 0;
				r.trimStart().length === n.value.length && (e = r.length - n.value.length), a != null && (n.selectionStart = a - e), o != null && (n.selectionEnd = o - e);
			});
		}
		let w = /* @__PURE__ */ N(), T = /* @__PURE__ */ P(!1), E = /* @__PURE__ */ P(), D = /* @__PURE__ */ P(), ee = /* @__PURE__ */ P(!1), te = /* @__PURE__ */ N(Number(e.rows)), ne = X(() => ["plain", "underlined"].includes(e.variant));
		wr(() => {
			e.autoGrow || (te.value = Number(e.rows));
		});
		function O() {
			Zn(() => {
				if (!m.value) return;
				if (g.value.firefox) {
					h.value = 12;
					return;
				}
				let { offsetWidth: e, clientWidth: t } = m.value;
				h.value = Math.max(0, e - t);
			}), e.autoGrow && Zn(() => {
				let t = T.value ? m.value : w.value;
				if (!t || !f.value) return;
				let { padding: n, lineHeight: r } = k(t), i = getComputedStyle(f.value.$el), a = Math.max(parseFloat(e.rows) * r + n, parseFloat(i.getPropertyValue("--v-input-control-height"))), o = e.maxHeight ? parseFloat(e.maxHeight) : parseFloat(e.maxRows) * r + n || Infinity;
				if (T.value) {
					E.value = Z(a), D.value = Number.isFinite(o) ? Z(o) : void 0, ee.value = Number.isFinite(o) && re(t) > o;
					return;
				}
				let s = t.scrollHeight;
				ee.value = s > o;
				let c = Yf(s, a, o);
				te.value = Math.floor((c - n) / r), p.value = Z(c);
			});
		}
		function re(e) {
			let t = e.style.overflowY;
			e.style.overflowY = "hidden";
			let n = e.scrollHeight;
			return e.style.overflowY = t, n;
		}
		function k(e) {
			let t = getComputedStyle(e);
			return {
				padding: parseFloat(t.getPropertyValue("--v-field-padding-top")) + parseFloat(t.getPropertyValue("--v-input-padding-top")) + parseFloat(t.getPropertyValue("--v-field-padding-bottom")),
				lineHeight: parseFloat(t.lineHeight)
			};
		}
		function ie() {
			if (!m.value) return;
			let e = m.value.offsetHeight, { padding: t, lineHeight: n } = k(m.value);
			te.value = Math.floor((e - t) / n), p.value = Z(e);
		}
		Qi(() => {
			T.value = kf, O();
		}), z(i, O), z(() => e.rows, O), z(() => e.maxHeight, O), z(() => e.maxRows, O), z(() => e.density, O), z(ee, O), z(te, (e) => {
			n("update:rows", e);
		});
		let ae;
		return z(w, (e) => {
			e ? (ae = new ResizeObserver(O), ae.observe(w.value)) : ae?.disconnect();
		}), ta(() => {
			ae?.disconnect();
		}), z([m, () => T.value && e.autoGrow], ([e, t], n, r) => {
			if (!e || !t) return;
			let i = new ResizeObserver(ie);
			i.observe(e), r(() => i.disconnect());
		}), uh(() => {
			let n = !!(r.counter || e.counter !== void 0 || e.counterValue != null), o = e.counter !== !1 && e.counter !== null && (e.persistentCounter || a.value), g = e.hideDetails !== !0 && !!(r.details || n), O = !!(r.details || n && o), [re, k] = Kf(t), { modelValue: ie, ...ae } = Ub.filterProps(e), oe = {
				...vC.filterProps(e),
				"onClick:clear": S
			};
			return K(Ub, Y({
				ref: d,
				modelValue: i.value,
				"onUpdate:modelValue": (e) => i.value = e,
				class: [
					"v-textarea v-text-field",
					{
						"v-textarea--prefixed": e.prefix,
						"v-textarea--suffixed": e.suffix,
						"v-text-field--prefixed": e.prefix,
						"v-text-field--suffixed": e.suffix,
						"v-textarea--auto-grow": e.autoGrow,
						"v-textarea--capped": e.autoGrow && ee.value,
						"v-textarea--field-sizing": e.autoGrow && T.value,
						"v-textarea--no-resize": e.noResize || e.autoGrow,
						"v-input--plain-underlined": ne.value
					},
					e.class
				],
				style: [{
					"--v-textarea-min-height": E.value,
					"--v-textarea-max-height": e.autoGrow && T.value ? D.value : e.maxHeight ? Z(e.maxHeight) : void 0,
					"--v-textarea-scroll-bar-width": Z(h.value)
				}, e.style]
			}, re, ae, {
				centerAffix: te.value === 1 && !ne.value,
				focused: a.value,
				detailsActive: O,
				indentDetails: e.indentDetails ?? !ne.value
			}), {
				...r,
				default: ({ id: t, isDisabled: n, isDirty: o, isReadonly: l, isValid: u, hasDetails: d }) => K(vC, Y({
					ref: f,
					style: { "--v-textarea-control-height": p.value },
					onClick: b,
					onMousedown: x,
					"onClick:prependInner": e["onClick:prependInner"],
					"onClick:appendInner": e["onClick:appendInner"]
				}, oe, {
					id: t.value,
					active: v.value || o.value,
					labelId: `${t.value}-label`,
					centerAffix: te.value === 1 && !ne.value,
					dirty: o.value || e.dirty,
					disabled: n.value,
					focused: a.value,
					details: d.value,
					error: u.value === !1
				}), {
					...r,
					default: ({ props: { class: r, ...a }, controlRef: o }) => G(V, null, [
						e.prefix && G("span", { class: "v-text-field__prefix" }, [e.prefix]),
						_r(G("textarea", Y({
							ref: (e) => m.value = o.value = e,
							class: r,
							value: i.value,
							onInput: C,
							autofocus: e.autofocus,
							readonly: l.value,
							disabled: n.value,
							placeholder: e.placeholder,
							rows: e.rows,
							name: _.fieldName.value,
							autocomplete: _.fieldAutocomplete.value,
							onFocus: y,
							onBlur: s,
							"aria-labelledby": `${t.value}-label`
						}, a, k), null), [[
							bv,
							{ handler: c },
							null,
							{ once: !0 }
						]]),
						e.autoGrow && !T.value && _r(G("textarea", {
							class: j([r, "v-textarea__sizer"]),
							id: `${a.id}-sizer`,
							"onUpdate:modelValue": (e) => i.value = e,
							ref: w,
							readonly: !0,
							"aria-hidden": "true"
						}, null), [[Xl, i.value]]),
						e.suffix && G("span", { class: "v-text-field__suffix" }, [e.suffix])
					])
				}),
				details: g ? (t) => G(V, null, [r.details?.(t), n && G(V, null, [G("span", null, null), K(pC, {
					active: o,
					value: l.value,
					max: u.value,
					disabled: e.disabled
				}, r.counter)])]) : void 0
			});
		}), Ab({}, d, f, m);
	}
}), lD = {
	collapse: "svg:M7.41,15.41L12,10.83L16.59,15.41L18,14L12,8L6,14L7.41,15.41Z",
	complete: "svg:M21,7L9,19L3.5,13.5L4.91,12.09L9,16.17L19.59,5.59L21,7Z",
	cancel: "svg:M12,2C17.53,2 22,6.47 22,12C22,17.53 17.53,22 12,22C6.47,22 2,17.53 2,12C2,6.47 6.47,2 12,2M15.59,7L12,10.59L8.41,7L7,8.41L10.59,12L7,15.59L8.41,17L12,13.41L15.59,17L17,15.59L13.41,12L17,8.41L15.59,7Z",
	close: "svg:M19,6.41L17.59,5L12,10.59L6.41,5L5,6.41L10.59,12L5,17.59L6.41,19L12,13.41L17.59,19L19,17.59L13.41,12L19,6.41Z",
	delete: "svg:M12,2C17.53,2 22,6.47 22,12C22,17.53 17.53,22 12,22C6.47,22 2,17.53 2,12C2,6.47 6.47,2 12,2M15.59,7L12,10.59L8.41,7L7,8.41L10.59,12L7,15.59L8.41,17L12,13.41L15.59,17L17,15.59L13.41,12L17,8.41L15.59,7Z",
	clear: "svg:M12,2C17.53,2 22,6.47 22,12C22,17.53 17.53,22 12,22C6.47,22 2,17.53 2,12C2,6.47 6.47,2 12,2M15.59,7L12,10.59L8.41,7L7,8.41L10.59,12L7,15.59L8.41,17L12,13.41L15.59,17L17,15.59L13.41,12L17,8.41L15.59,7Z",
	success: "svg:M12,2C17.52,2 22,6.48 22,12C22,17.52 17.52,22 12,22C6.48,22 2,17.52 2,12C2,6.48 6.48,2 12,2M11,16.5L18,9.5L16.59,8.09L11,13.67L7.91,10.59L6.5,12L11,16.5Z",
	info: "svg:M13,9H11V7H13M13,17H11V11H13M12,2C6.48,2 2,6.48 2,12C2,17.52 6.48,22 12,22C17.52,22 22,17.52 22,12C22,6.48 17.52,2 12,2Z",
	warning: "svg:M13,13H11V7H13M13,17H11V15H13M12,2A10,10 0 0,0 2,12A10,10 0 0,0 12,22A10,10 0 0,0 22,12A10,10 0 0,0 12,2Z",
	error: "svg:M12,2C17.53,2 22,6.47 22,12C22,17.53 17.53,22 12,22C6.47,22 2,17.53 2,12C2,6.47 6.47,2 12,2M15.59,7L12,10.59L8.41,7L7,8.41L10.59,12L7,15.59L8.41,17L12,13.41L15.59,17L17,15.59L13.41,12L17,8.41L15.59,7Z",
	prev: "svg:M15.41,16.58L10.83,12L15.41,7.41L14,6L8,12L14,18L15.41,16.58Z",
	next: "svg:M8.59,16.58L13.17,12L8.59,7.41L10,6L16,12L10,18L8.59,16.58Z",
	checkboxOn: "svg:M10,17L5,12L6.41,10.58L10,14.17L17.59,6.58L19,8M19,3H5C3.89,3 3,3.89 3,5V19C3,20.1 3.9,21 5,21H19C20.1,21 21,20.1 21,19V5C21,3.89 20.1,3 19,3Z",
	checkboxOff: "svg:M19,3H5C3.89,3 3,3.89 3,5V19C3,20.1 3.9,21 5,21H19C20.1,21 21,20.1 21,19V5C21,3.89 20.1,3 19,3M19,5V19H5V5H19Z",
	checkboxIndeterminate: "svg:M17,13H7V11H17M19,3H5C3.89,3 3,3.89 3,5V19C3,20.1 3.9,21 5,21H19C20.1,21 21,20.1 21,19V5C21,3.89 20.1,3 19,3Z",
	delimiter: "svg:M12,2C6.48,2 2,6.48 2,12C2,17.52 6.48,22 12,22C17.52,22 22,17.52 22,12C22,6.48 17.52,2 12,2Z",
	sortAsc: "svg:M13,20H11V8L5.5,13.5L4.08,12.08L12,4.16L19.92,12.08L18.5,13.5L13,8V20Z",
	sortDesc: "svg:M11,4H13V16L18.5,10.5L19.92,11.92L12,19.84L4.08,11.92L5.5,10.5L11,16V4Z",
	expand: "svg:M7.41,8.58L12,13.17L16.59,8.58L18,10L12,16L6,10L7.41,8.58Z",
	menu: "svg:M3,6H21V8H3V6M3,11H21V13H3V11M3,16H21V18H3V16Z",
	subgroup: "svg:M7,10L12,15L17,10H7Z",
	dropdown: "svg:M7,10L12,15L17,10H7Z",
	radioOn: "svg:M12,20C7.58,20 4,16.42 4,12C4,7.58 7.58,4 12,4C16.42,4 20,7.58 20,12C20,16.42 16.42,20 12,20M12,2C6.48,2 2,6.48 2,12C2,17.52 6.48,22 12,22C17.52,22 22,17.52 22,12C22,6.48 17.52,2 12,2M12,7C9.24,7 7,9.24 7,12C7,14.76 9.24,17 12,17C14.76,17 17,14.76 17,12C17,9.24 14.76,7 12,7Z",
	radioOff: "svg:M12,20C7.58,20 4,16.42 4,12C4,7.58 7.58,4 12,4C16.42,4 20,7.58 20,12C20,16.42 16.42,20 12,20M12,2C6.48,2 2,6.48 2,12C2,17.52 6.48,22 12,22C17.52,22 22,17.52 22,12C22,6.48 17.52,2 12,2Z",
	edit: "svg:M20.71,7.04C21.1,6.65 21.1,6 20.71,5.63L18.37,3.29C18,2.9 17.35,2.9 16.96,3.29L15.12,5.12L18.87,8.87M3,17.25V21H6.75L17.81,9.93L14.06,6.18L3,17.25Z",
	ratingEmpty: "svg:M12,15.39L8.24,17.66L9.23,13.38L5.91,10.5L10.29,10.13L12,6.09L13.71,10.13L18.09,10.5L14.77,13.38L15.76,17.66M22,9.24L14.81,8.63L12,2L9.19,8.63L2,9.24L7.45,13.97L5.82,21L12,17.27L18.18,21L16.54,13.97L22,9.24Z",
	ratingFull: "svg:M12,17.27L18.18,21L16.54,13.97L22,9.24L14.81,8.62L12,2L9.19,8.62L2,9.24L7.45,13.97L5.82,21L12,17.27Z",
	ratingHalf: "svg:M12,15.4V6.1L13.71,10.13L18.09,10.5L14.77,13.39L15.76,17.67M22,9.24L14.81,8.63L12,2L9.19,8.63L2,9.24L7.45,13.97L5.82,21L12,17.27L18.18,21L16.54,13.97L22,9.24Z",
	loading: "svg:M19,8L15,12H18C18,15.31 15.31,18 12,18C11,18 10.03,17.75 9.2,17.3L7.74,18.76C8.97,19.54 10.43,20 12,20C16.42,20 20,16.42 20,12H23M6,12C6,8.69 8.69,6 12,6C13,6 13.97,6.25 14.8,6.7L16.26,5.24C15.03,4.46 13.57,4 12,4C7.58,4 4,7.58 4,12H1L5,16L9,12",
	first: "svg:M18.41,16.59L13.82,12L18.41,7.41L17,6L11,12L17,18L18.41,16.59M6,6H8V18H6V6Z",
	last: "svg:M5.59,7.41L10.18,12L5.59,16.59L7,18L13,12L7,6L5.59,7.41M16,6H18V18H16V6Z",
	unfold: "svg:M12,18.17L8.83,15L7.42,16.41L12,21L16.59,16.41L15.17,15M12,5.83L15.17,9L16.58,7.59L12,3L7.41,7.59L8.83,9L12,5.83Z",
	file: "svg:M16.5,6V17.5C16.5,19.71 14.71,21.5 12.5,21.5C10.29,21.5 8.5,19.71 8.5,17.5V5C8.5,3.62 9.62,2.5 11,2.5C12.38,2.5 13.5,3.62 13.5,5V15.5C13.5,16.05 13.05,16.5 12.5,16.5C11.95,16.5 11.5,16.05 11.5,15.5V6H10V15.5C10,16.88 11.12,18 12.5,18C13.88,18 15,16.88 15,15.5V5C15,2.79 13.21,1 11,1C8.79,1 7,2.79 7,5V17.5C7,20.54 9.46,23 12.5,23C15.54,23 18,20.54 18,17.5V6H16.5Z",
	plus: "svg:M19,13H13V19H11V13H5V11H11V5H13V11H19V13Z",
	minus: "svg:M19,13H5V11H19V13Z",
	calendar: "svg:M19,19H5V8H19M16,1V3H8V1H6V3H5C3.89,3 3,3.89 3,5V19A2,2 0 0,0 5,21H19A2,2 0 0,0 21,19V5C21,3.89 20.1,3 19,3H18V1M17,12H12V17H17V12Z",
	clock: "svg:M12,20A8,8 0 0,0 20,12A8,8 0 0,0 12,4A8,8 0 0,0 4,12A8,8 0 0,0 12,20M12,2A10,10 0 0,1 22,12A10,10 0 0,1 12,22C6.47,22 2,17.5 2,12A10,10 0 0,1 12,2M12.5,7V12.25L17,14.92L16.25,16.15L11,13V7H12.5Z",
	treeviewCollapse: "svg:M7,10L12,15L17,10H7Z",
	treeviewExpand: "svg:M10,17L15,12L10,7V17Z",
	tableGroupExpand: "svg:M8.59,16.58L13.17,12L8.59,7.41L10,6L16,12L10,18L8.59,16.58Z",
	tableGroupCollapse: "svg:M7.41,8.58L12,13.17L16.59,8.58L18,10L12,16L6,10L7.41,8.58Z",
	eyeDropper: "svg:M19.35,11.72L17.22,13.85L15.81,12.43L8.1,20.14L3.5,22L2,20.5L3.86,15.9L11.57,8.19L10.15,6.78L12.28,4.65L19.35,11.72M16.76,3C17.93,1.83 19.83,1.83 21,3C22.17,4.17 22.17,6.07 21,7.24L19.08,9.16L14.84,4.92L16.76,3M5.56,17.03L4.5,19.5L6.97,18.44L14.4,11L13,9.6L5.56,17.03Z",
	upload: "svg:M11 20H6.5q-2.28 0-3.89-1.57Q1 16.85 1 14.58q0-1.95 1.17-3.48q1.18-1.53 3.08-1.95q.63-2.3 2.5-3.72Q9.63 4 12 4q2.93 0 4.96 2.04Q19 8.07 19 11q1.73.2 2.86 1.5q1.14 1.28 1.14 3q0 1.88-1.31 3.19T18.5 20H13v-7.15l1.6 1.55L16 13l-4-4l-4 4l1.4 1.4l1.6-1.55Z",
	color: "svg:M17.5 12a1.5 1.5 0 0 1-1.5-1.5A1.5 1.5 0 0 1 17.5 9a1.5 1.5 0 0 1 1.5 1.5a1.5 1.5 0 0 1-1.5 1.5m-3-4A1.5 1.5 0 0 1 13 6.5A1.5 1.5 0 0 1 14.5 5A1.5 1.5 0 0 1 16 6.5A1.5 1.5 0 0 1 14.5 8m-5 0A1.5 1.5 0 0 1 8 6.5A1.5 1.5 0 0 1 9.5 5A1.5 1.5 0 0 1 11 6.5A1.5 1.5 0 0 1 9.5 8m-3 4A1.5 1.5 0 0 1 5 10.5A1.5 1.5 0 0 1 6.5 9A1.5 1.5 0 0 1 8 10.5A1.5 1.5 0 0 1 6.5 12M12 3a9 9 0 0 0-9 9a9 9 0 0 0 9 9a1.5 1.5 0 0 0 1.5-1.5c0-.39-.15-.74-.39-1c-.23-.27-.38-.62-.38-1a1.5 1.5 0 0 1 1.5-1.5H16a5 5 0 0 0 5-5c0-4.42-4.03-8-9-8",
	command: "svg:M6,2A4,4 0 0,1 10,6V8H14V6A4,4 0 0,1 18,2A4,4 0 0,1 22,6A4,4 0 0,1 18,10H16V14H18A4,4 0 0,1 22,18A4,4 0 0,1 18,22A4,4 0 0,1 14,18V16H10V18A4,4 0 0,1 6,22A4,4 0 0,1 2,18A4,4 0 0,1 6,14H8V10H6A4,4 0 0,1 2,6A4,4 0 0,1 6,2M16,18A2,2 0 0,0 18,20A2,2 0 0,0 20,18A2,2 0 0,0 18,16H16V18M14,10H10V14H14V10M6,16A2,2 0 0,0 4,18A2,2 0 0,0 6,20A2,2 0 0,0 8,18V16H6M8,6A2,2 0 0,0 6,4A2,2 0 0,0 4,6A2,2 0 0,0 6,8H8V6M18,8A2,2 0 0,0 20,6A2,2 0 0,0 18,4A2,2 0 0,0 16,6V8H18Z",
	ctrl: "svg:M19.78,11.78L18.36,13.19L12,6.83L5.64,13.19L4.22,11.78L12,4L19.78,11.78Z",
	space: "svg:M3 15H5V19H19V15H21V19C21 20.1 20.1 21 19 21H5C3.9 21 3 20.1 3 19V15Z",
	shift: "svg:M15 18v-6h2.17L12 6.83L6.83 12H9v6zM12 4l10 10h-5v6H7v-6H2z",
	alt: "svg:M3 4h6.11l7.04 14H21v2h-6.12L7.84 6H3zm11 0h7v2h-7z",
	enter: "svg:M19 7v4H5.83l3.58-3.59L8 6l-6 6l6 6l1.41-1.42L5.83 13H21V7z",
	arrowup: "svg:M13 20h-2V8l-5.5 5.5l-1.42-1.42L12 4.16l7.92 7.92l-1.42 1.42L13 8z",
	arrowdown: "svg:M11 4h2v12l5.5-5.5l1.42 1.42L12 19.84l-7.92-7.92L5.5 10.5L11 16z",
	arrowleft: "svg:M20 11v2H8l5.5 5.5l-1.42 1.42L4.16 12l7.92-7.92L13.5 5.5L8 11z",
	arrowright: "svg:M4 11v2h12l-5.5 5.5l1.42 1.42L19.84 12l-7.92-7.92L10.5 5.5L16 11z",
	backspace: "svg:M19 15.59L17.59 17L14 13.41L10.41 17L9 15.59L12.59 12L9 8.41L10.41 7L14 10.59L17.59 7L19 8.41L15.41 12zM22 3a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H7c-.69 0-1.23-.36-1.59-.89L0 12l5.41-8.12C5.77 3.35 6.31 3 7 3zm0 2H7l-4.72 7L7 19h15z",
	play: "svg:M8,5.14V19.14L19,12.14L8,5.14Z",
	pause: "svg:M14,19H18V5H14M6,19H10V5H6V19Z",
	fullscreen: "svg:M5,5H10V7H7V10H5V5M14,5H19V10H17V7H14V5M17,14H19V19H14V17H17V14M10,17V19H5V14H7V17H10Z",
	fullscreenExit: "svg:M14,14H19V16H16V19H14V14M5,14H10V19H8V16H5V14M8,5H10V10H5V8H8V5M19,8V10H14V5H16V8H19Z",
	volumeHigh: "svg:M14,3.23V5.29C16.89,6.15 19,8.83 19,12C19,15.17 16.89,17.84 14,18.7V20.77C18,19.86 21,16.28 21,12C21,7.72 18,4.14 14,3.23M16.5,12C16.5,10.23 15.5,8.71 14,7.97V16C15.5,15.29 16.5,13.76 16.5,12M3,9V15H7L12,20V4L7,9H3Z",
	volumeMedium: "svg:M5,9V15H9L14,20V4L9,9M18.5,12C18.5,10.23 17.5,8.71 16,7.97V16C17.5,15.29 18.5,13.76 18.5,12Z",
	volumeLow: "svg:M7,9V15H11L16,20V4L11,9H7Z",
	volumeOff: "svg:M5.64,3.64L21.36,19.36L19.95,20.78L16,16.83V20L11,15H7V9H8.17L4.22,5.05L5.64,3.64M16,4V11.17L12.41,7.58L16,4Z",
	search: "svg:M9.5,3A6.5,6.5 0 0,1 16,9.5C16,11.11 15.41,12.59 14.44,13.73L14.71,14H15.5L20.5,19L19,20.5L14,15.5V14.71L13.73,14.44C12.59,15.41 11.11,16 9.5,16A6.5,6.5 0 0,1 3,9.5A6.5,6.5 0 0,1 9.5,3M9.5,5C7,5 5,7 5,9.5C5,12 7,14 9.5,14C12,14 14,12 14,9.5C14,7 12,5 9.5,5Z"
}, uD = { component: gh }, dD = "M9,11H15V8L19,12L15,16V13H9V16L5,12L9,8V11M2,20V4H4V20H2M20,20V4H22V20H20Z", fD = "M12,7L17,12H14V16H10V12H7L12,7M12,22A10,10 0 0,1 2,12A10,10 0 0,1 12,2A10,10 0 0,1 22,12A10,10 0 0,1 12,22M12,20A8,8 0 0,0 20,12A8,8 0 0,0 12,4A8,8 0 0,0 4,12A8,8 0 0,0 12,20Z", pD = "M15.41,16.58L10.83,12L15.41,7.41L14,6L8,12L14,18L15.41,16.58Z", mD = "M8.59,16.58L13.17,12L8.59,7.41L10,6L16,12L10,18L8.59,16.58Z", hD = "M19,6.41L17.59,5L12,10.59L6.41,5L5,6.41L10.59,12L5,17.59L6.41,19L12,13.41L17.59,19L19,17.59L13.41,12L19,6.41Z", gD = "M12,8A4,4 0 0,1 16,12A4,4 0 0,1 12,16A4,4 0 0,1 8,12A4,4 0 0,1 12,8M12,10A2,2 0 0,0 10,12A2,2 0 0,0 12,14A2,2 0 0,0 14,12A2,2 0 0,0 12,10M10,22C9.75,22 9.54,21.82 9.5,21.58L9.13,18.93C8.5,18.68 7.96,18.34 7.44,17.94L4.95,18.95C4.73,19.03 4.46,18.95 4.34,18.73L2.34,15.27C2.21,15.05 2.27,14.78 2.46,14.63L4.57,12.97L4.5,12L4.57,11L2.46,9.37C2.27,9.22 2.21,8.95 2.34,8.73L4.34,5.27C4.46,5.05 4.73,4.96 4.95,5.05L7.44,6.05C7.96,5.66 8.5,5.32 9.13,5.07L9.5,2.42C9.54,2.18 9.75,2 10,2H14C14.25,2 14.46,2.18 14.5,2.42L14.87,5.07C15.5,5.32 16.04,5.66 16.56,6.05L19.05,5.05C19.27,4.96 19.54,5.05 19.66,5.27L21.66,8.73C21.79,8.95 21.73,9.22 21.54,9.37L19.43,11L19.5,12L19.43,13L21.54,14.63C21.73,14.78 21.79,15.05 21.66,15.27L19.66,18.73C19.54,18.95 19.27,19.04 19.05,18.95L16.56,17.95C16.04,18.34 15.5,18.68 14.87,18.93L14.5,21.58C14.46,21.82 14.25,22 14,22H10M11.25,4L10.88,6.61C9.68,6.86 8.62,7.5 7.85,8.39L5.44,7.35L4.69,8.65L6.8,10.2C6.4,11.37 6.4,12.64 6.8,13.8L4.68,15.36L5.43,16.66L7.86,15.62C8.63,16.5 9.68,17.14 10.87,17.38L11.24,20H12.76L13.13,17.39C14.32,17.14 15.37,16.5 16.14,15.62L18.57,16.66L19.32,15.36L17.2,13.81C17.6,12.64 17.6,11.37 17.2,10.2L19.31,8.65L18.56,7.35L16.15,8.39C15.38,7.5 14.32,6.86 13.12,6.62L12.75,4H11.25Z", _D = "M20,19V7H4V19H20M20,3A2,2 0 0,1 22,5V19A2,2 0 0,1 20,21H4A2,2 0 0,1 2,19V5C2,3.89 2.9,3 4,3H20M13,17V15H18V17H13M9.58,13L5.57,9H8.4L11.7,12.3C12.09,12.69 12.09,13.33 11.7,13.72L8.42,17H5.59L9.58,13Z", vD = "M19,21H8V7H19M19,5H8A2,2 0 0,0 6,7V21A2,2 0 0,0 8,23H19A2,2 0 0,0 21,21V7A2,2 0 0,0 19,5M16,1H4A2,2 0 0,0 2,3V17H4V3H16V1Z", yD = "M12,3C7.58,3 4,4.79 4,7C4,9.21 7.58,11 12,11C16.42,11 20,9.21 20,7C20,4.79 16.42,3 12,3M4,9V12C4,14.21 7.58,16 12,16C16.42,16 20,14.21 20,12V9C20,11.21 16.42,13 12,13C7.58,13 4,11.21 4,9M4,14V17C4,19.21 7.58,21 12,21C16.42,21 20,19.21 20,17V14C20,16.21 16.42,18 12,18C7.58,18 4,16.21 4,14Z", bD = "M11,3C15.42,3 19,4.79 19,7C19,9.21 15.42,11 11,11C6.58,11 3,9.21 3,7C3,4.79 6.58,3 11,3M19,12.03C17.11,12.24 15.57,13.62 15.13,15.43C13.92,15.79 12.5,16 11,16C6.58,16 3,14.21 3,12V9C3,11.21 6.58,13 11,13C15.42,13 19,11.21 19,9V12.03M14,17.71V20.71C13.07,20.9 12.06,21 11,21C6.58,21 3,19.21 3,17V14C3,16.21 6.58,18 11,18C12.06,18 13.07,17.9 14,17.71M19.5,14A2.5,2.5 0 0,1 22,16.5V17A1,1 0 0,1 23,18V22A1,1 0 0,1 22,23H17A1,1 0 0,1 16,22V18A1,1 0 0,1 17,17V16.5A2.5,2.5 0 0,1 19.5,14M19.5,15A1.5,1.5 0 0,0 18,16.5V17H21V16.5A1.5,1.5 0 0,0 19.5,15Z", xD = "M5,20H19V18H5M19,9H15V3H9V9H5L12,16L19,9Z", SD = "M12,9A3,3 0 0,0 9,12A3,3 0 0,0 12,15A3,3 0 0,0 15,12A3,3 0 0,0 12,9M12,17A5,5 0 0,1 7,12A5,5 0 0,1 12,7A5,5 0 0,1 17,12A5,5 0 0,1 12,17M12,4.5C7,4.5 2.73,7.61 1,12C2.73,16.39 7,19.5 12,19.5C17,19.5 21.27,16.39 23,12C21.27,7.61 17,4.5 12,4.5Z", CD = "M17 4H20C21.1 4 22 4.9 22 6V8H20V6H17V4M4 8V6H7V4H4C2.9 4 2 4.9 2 6V8H4M20 16V18H17V20H20C21.1 20 22 19.1 22 18V16H20M7 18H4V16H2V18C2 19.1 2.9 20 4 20H7V18M18 8H6V16H18V8Z", wD = "M19.5 17C19.36 17 19.24 17 19.11 17.04L17.5 13.8C17.95 13.35 18.25 12.71 18.25 12C18.25 10.62 17.13 9.5 15.75 9.5C15.61 9.5 15.5 9.5 15.35 9.54L13.74 6.3C14.21 5.84 14.5 5.21 14.5 4.5C14.5 3.12 13.38 2 12 2S9.5 3.12 9.5 4.5C9.5 5.2 9.79 5.84 10.26 6.29L8.65 9.54C8.5 9.5 8.39 9.5 8.25 9.5C6.87 9.5 5.75 10.62 5.75 12C5.75 12.71 6.04 13.34 6.5 13.79L4.89 17.04C4.76 17 4.64 17 4.5 17C3.12 17 2 18.12 2 19.5C2 20.88 3.12 22 4.5 22S7 20.88 7 19.5C7 18.8 6.71 18.16 6.24 17.71L7.86 14.46C8 14.5 8.12 14.5 8.25 14.5C8.38 14.5 8.5 14.5 8.63 14.46L10.26 17.71C9.79 18.16 9.5 18.8 9.5 19.5C9.5 20.88 10.62 22 12 22S14.5 20.88 14.5 19.5C14.5 18.12 13.38 17 12 17C11.87 17 11.74 17 11.61 17.04L10 13.8C10.45 13.35 10.75 12.71 10.75 12C10.75 11.3 10.46 10.67 10 10.21L11.61 6.96C11.74 7 11.87 7 12 7C12.13 7 12.26 7 12.39 6.96L14 10.21C13.54 10.66 13.25 11.3 13.25 12C13.25 13.38 14.37 14.5 15.75 14.5C15.88 14.5 16 14.5 16.13 14.46L17.76 17.71C17.29 18.16 17 18.8 17 19.5C17 20.88 18.12 22 19.5 22S22 20.88 22 19.5C22 18.12 20.88 17 19.5 17M4.5 20.5C3.95 20.5 3.5 20.05 3.5 19.5S3.95 18.5 4.5 18.5 5.5 18.95 5.5 19.5 5.05 20.5 4.5 20.5M13 19.5C13 20.05 12.55 20.5 12 20.5S11 20.05 11 19.5 11.45 18.5 12 18.5 13 18.95 13 19.5M7.25 12C7.25 11.45 7.7 11 8.25 11S9.25 11.45 9.25 12 8.8 13 8.25 13 7.25 12.55 7.25 12M11 4.5C11 3.95 11.45 3.5 12 3.5S13 3.95 13 4.5 12.55 5.5 12 5.5 11 5.05 11 4.5M14.75 12C14.75 11.45 15.2 11 15.75 11S16.75 11.45 16.75 12 16.3 13 15.75 13 14.75 12.55 14.75 12M19.5 20.5C18.95 20.5 18.5 20.05 18.5 19.5S18.95 18.5 19.5 18.5 20.5 18.95 20.5 19.5 20.05 20.5 19.5 20.5Z", TD = "M11,18H13V16H11V18M12,2A10,10 0 0,0 2,12A10,10 0 0,0 12,22A10,10 0 0,0 22,12A10,10 0 0,0 12,2M12,20C7.59,20 4,16.41 4,12C4,7.59 7.59,4 12,4C16.41,4 20,7.59 20,12C20,16.41 16.41,20 12,20M12,6A4,4 0 0,0 8,10H10A2,2 0 0,1 12,8A2,2 0 0,1 14,10C14,12 11,11.75 11,15H13C13,12.75 16,12.5 16,10A4,4 0 0,0 12,6Z", ED = "M4,6H20V16H4M20,18A2,2 0 0,0 22,16V6C22,4.89 21.1,4 20,4H4C2.89,4 2,4.89 2,6V16A2,2 0 0,0 4,18H0V20H24V18H20Z", DD = "M17 7L15.59 8.41L18.17 11H8V13H18.17L15.59 15.58L17 17L22 12M4 5H12V3H4C2.9 3 2 3.9 2 5V19C2 20.1 2.9 21 4 21H12V19H4V5Z", OD = "M9.5,3A6.5,6.5 0 0,1 16,9.5C16,11.11 15.41,12.59 14.44,13.73L14.71,14H15.5L20.5,19L19,20.5L14,15.5V14.71L13.73,14.44C12.59,15.41 11.11,16 9.5,16A6.5,6.5 0 0,1 3,9.5A6.5,6.5 0 0,1 9.5,3M9.5,5C7,5 5,7 5,9.5C5,12 7,14 9.5,14C12,14 14,12 14,9.5C14,7 12,5 9.5,5Z", kD = "M15.5,14H14.71L14.43,13.73C15.41,12.59 16,11.11 16,9.5A6.5,6.5 0 0,0 9.5,3A6.5,6.5 0 0,0 3,9.5A6.5,6.5 0 0,0 9.5,16C11.11,16 12.59,15.41 13.73,14.43L14,14.71V15.5L19,20.5L20.5,19L15.5,14M9.5,14C7,14 5,12 5,9.5C5,7 7,5 9.5,5C12,5 14,7 14,9.5C14,12 12,14 9.5,14M7,9H12V10H7V9Z", AD = "M15.5,14L20.5,19L19,20.5L14,15.5V14.71L13.73,14.43C12.59,15.41 11.11,16 9.5,16A6.5,6.5 0 0,1 3,9.5A6.5,6.5 0 0,1 9.5,3A6.5,6.5 0 0,1 16,9.5C16,11.11 15.41,12.59 14.43,13.73L14.71,14H15.5M9.5,14C12,14 14,12 14,9.5C14,7 12,5 9.5,5C7,5 5,7 5,9.5C5,12 7,14 9.5,14M12,10H10V12H9V10H7V9H9V7H10V9H12V10Z", jD = "M21,16V4H3V16H21M21,2A2,2 0 0,1 23,4V16A2,2 0 0,1 21,18H14V20H16V22H8V20H10V18H3C1.89,18 1,17.1 1,16V4C1,2.89 1.89,2 3,2H21M5,6H14V11H5V6M15,6H19V8H15V6M19,9V14H15V9H19M5,12H9V14H5V12M10,12H14V14H10V12Z", MD = "M14,3V5H17.59L7.76,14.83L9.17,16.24L19,6.41V10H21V3M19,19H5V5H12V3H5C3.89,3 3,3.9 3,5V19A2,2 0 0,0 5,21H19A2,2 0 0,0 21,19V12H19V19Z", ND = "M21,16.5C21,16.88 20.79,17.21 20.47,17.38L12.57,21.82C12.41,21.94 12.21,22 12,22C11.79,22 11.59,21.94 11.43,21.82L3.53,17.38C3.21,17.21 3,16.88 3,16.5V7.5C3,7.12 3.21,6.79 3.53,6.62L11.43,2.18C11.59,2.06 11.79,2 12,2C12.21,2 12.41,2.06 12.57,2.18L20.47,6.62C20.79,6.79 21,7.12 21,7.5V16.5M12,4.15L10.11,5.22L16,8.61L17.96,7.5L12,4.15M6.04,7.5L12,10.85L13.96,9.75L8.08,6.35L6.04,7.5M5,15.91L11,19.29V12.58L5,9.21V15.91M19,15.91V9.21L13,12.58V19.29L19,15.91Z", PD = "M14,19H18V5H14M6,19H10V5H6V19Z", FD = "M20.71,7.04C21.1,6.65 21.1,6 20.71,5.63L18.37,3.29C18,2.9 17.35,2.9 16.96,3.29L15.12,5.12L18.87,8.87M3,17.25V21H6.75L17.81,9.93L14.06,6.18L3,17.25Z", ID = "M8,5.14V19.14L19,12.14L8,5.14Z", LD = "M17.65,6.35C16.2,4.9 14.21,4 12,4A8,8 0 0,0 4,12A8,8 0 0,0 12,20C15.73,20 18.84,17.45 19.73,14H17.65C16.83,16.33 14.61,18 12,18A6,6 0 0,1 6,12A6,6 0 0,1 12,6C13.66,6 15.14,6.69 16.22,7.78L13,11H20V4L17.65,6.35Z", RD = "M13,3A9,9 0 0,0 4,12H1L4.89,15.89L4.96,16.03L9,12H6A7,7 0 0,1 13,5A7,7 0 0,1 20,12A7,7 0 0,1 13,19C11.07,19 9.32,18.21 8.06,16.94L6.64,18.36C8.27,20 10.5,21 13,21A9,9 0 0,0 22,12A9,9 0 0,0 13,3Z", zD = "M13,19H14A1,1 0 0,1 15,20H22V22H15A1,1 0 0,1 14,23H10A1,1 0 0,1 9,22H2V20H9A1,1 0 0,1 10,19H11V17H4A1,1 0 0,1 3,16V12A1,1 0 0,1 4,11H20A1,1 0 0,1 21,12V16A1,1 0 0,1 20,17H13V19M4,3H20A1,1 0 0,1 21,4V8A1,1 0 0,1 20,9H4A1,1 0 0,1 3,8V4A1,1 0 0,1 4,3M9,7H10V5H9V7M9,15H10V13H9V15M5,5V7H7V5H5M5,13V15H7V13H5Z", BD = "M21,11C21,16.55 17.16,21.74 12,23C6.84,21.74 3,16.55 3,11V5L12,1L21,5V11M12,21C15.75,20 19,15.54 19,11.22V6.3L12,3.18L5,6.3V11.22C5,15.54 8.25,20 12,21M11,7H13V13H11V7M11,15H13V17H11V15Z", VD = "M9,2V8H11V11H5C3.89,11 3,11.89 3,13V16H1V22H7V16H5V13H11V16H9V22H15V16H13V13H19V16H17V22H23V16H21V13C21,11.89 20.11,11 19,11H13V8H15V2H9Z", HD = "M21,9L17,5V8H10V10H17V13M7,11L3,15L7,19V16H14V14H7V11Z", UD = "M5,4H19A2,2 0 0,1 21,6V18A2,2 0 0,1 19,20H5A2,2 0 0,1 3,18V6A2,2 0 0,1 5,4M5,8V12H11V8H5M13,8V12H19V8H13M5,14V18H11V14H5M13,14V18H19V14H13Z", WD = "M8,2H16A2,2 0 0,1 18,4V20A2,2 0 0,1 16,22H8A2,2 0 0,1 6,20V4A2,2 0 0,1 8,2M8,10V14H16V10H8M8,16V20H16V16H8M8,4V8H16V4H8Z", GD = "M5,3C3.89,3 3,3.89 3,5V19C3,20.11 3.89,21 5,21H19C20.11,21 21,20.11 21,19V5C21,3.89 20.11,3 19,3H5M5,5H19V19H5V5M7,7V9H17V7H7M7,11V13H17V11H7M7,15V17H14V15H7Z", KD = "M9,3V4H4V6H5V19A2,2 0 0,0 7,21H17A2,2 0 0,0 19,19V6H20V4H15V3H9M7,6H17V19H7V6M9,8V17H11V8H9M13,8V17H15V8H13Z", qD = "M3,17V19H9V17H3M3,5V7H13V5H3M13,21V19H21V17H13V15H11V21H13M7,9V11H3V13H7V15H9V9H7M21,13V11H11V13H21M15,9H17V7H21V5H17V3H15V9Z", JD = "M16.36,14C16.44,13.34 16.5,12.68 16.5,12C16.5,11.32 16.44,10.66 16.36,10H19.74C19.9,10.64 20,11.31 20,12C20,12.69 19.9,13.36 19.74,14M14.59,19.56C15.19,18.45 15.65,17.25 15.97,16H18.92C17.96,17.65 16.43,18.93 14.59,19.56M14.34,14H9.66C9.56,13.34 9.5,12.68 9.5,12C9.5,11.32 9.56,10.65 9.66,10H14.34C14.43,10.65 14.5,11.32 14.5,12C14.5,12.68 14.43,13.34 14.34,14M12,19.96C11.17,18.76 10.5,17.43 10.09,16H13.91C13.5,17.43 12.83,18.76 12,19.96M8,8H5.08C6.03,6.34 7.57,5.06 9.4,4.44C8.8,5.55 8.35,6.75 8,8M5.08,16H8C8.35,17.25 8.8,18.45 9.4,19.56C7.57,18.93 6.03,17.65 5.08,16M4.26,14C4.1,13.36 4,12.69 4,12C4,11.31 4.1,10.64 4.26,10H7.64C7.56,10.66 7.5,11.32 7.5,12C7.5,12.68 7.56,13.34 7.64,14M12,4.03C12.83,5.23 13.5,6.57 13.91,8H10.09C10.5,6.57 11.17,5.23 12,4.03M18.92,8H15.97C15.65,6.75 15.19,5.55 14.59,4.44C16.43,5.07 17.96,6.34 18.92,8M12,2C6.47,2 2,6.5 2,12A10,10 0 0,0 12,22A10,10 0 0,0 22,12A10,10 0 0,0 12,2Z";
// src/store.js
async function YD(e, t, n) {
	let r = new AbortController(), i = () => r.abort();
	n?.aborted ? r.abort() : n?.addEventListener("abort", i, { once: !0 });
	let a = t ? null : setTimeout(() => r.abort(), 8e3);
	try {
		let n = await fetch(e, t ? {
			method: "POST",
			headers: { "Content-Type": "application/json" },
			body: JSON.stringify(t),
			signal: r.signal
		} : { signal: r.signal }), i = await n.json();
		if (!n.ok) throw Error(i.error || `Request failed (${n.status})`);
		return i;
	} finally {
		clearTimeout(a), n?.removeEventListener("abort", i);
	}
}
var XD = /* @__PURE__ */ Zt({
	show: !1,
	text: "",
	color: "info"
}), ZD = (e, t = "info") => Object.assign(XD, {
	show: !0,
	text: e,
	color: t
}), QD = /* @__PURE__ */ N("map"), $D = /* @__PURE__ */ N(null), eO = /* @__PURE__ */ N(null);
function tO(e) {
	eO.value = e, QD.value = "map";
}
function nO(e = "all", t = "") {
	$D.value = {
		source: e,
		query: t
	}, QD.value = "traffic";
}
var rO = {
	map: {
		labels: !0,
		animate: !0,
		metrics: !0,
		lanes: !0,
		pin: !0,
		scale: 1,
		anchor: .07,
		layers: [
			1,
			2,
			3
		],
		kinds: [
			"vpn",
			"ip",
			"inspect",
			"data",
			"control"
		],
		pos: {}
	},
	traffic: {
		source: "packets",
		query: "",
		columns: [
			"created_at",
			"kind",
			"protocol",
			"host",
			"source",
			"destination",
			"length",
			"status",
			"summary"
		],
		density: "compact",
		refreshMs: 2500,
		pageSize: 25,
		cards: [
			"matching",
			"decrypted",
			"encrypted",
			"failed",
			"stored"
		],
		wide: !1
	}
}, iO = "vpn4hound.ui.v1";
function aO() {
	try {
		let e = JSON.parse(localStorage.getItem(iO) || "{}");
		return {
			map: {
				...rO.map,
				...e.map
			},
			traffic: {
				...rO.traffic,
				...e.traffic
			}
		};
	} catch {
		return structuredClone(rO);
	}
}
var oO = /* @__PURE__ */ Zt(aO());
z(oO, () => {
	try {
		localStorage.setItem(iO, JSON.stringify(oO));
	} catch {}
}, { deep: !0 });
var sO = (e) => Object.assign(oO[e], structuredClone(rO[e])), cO = /* @__PURE__ */ Zt({
	state: null,
	diag: null,
	inspection: null,
	packets: null,
	error: "",
	now: Date.now()
}), lO = {
	state: () => YD("/api/manage/state"),
	diag: () => YD("/api/manage/diagnostics"),
	inspection: () => YD("/api/inspection"),
	packets: () => YD("/api/packets?limit=1")
}, uO = /* @__PURE__ */ new Set();
async function dO(e) {
	if (!uO.has(e)) {
		uO.add(e);
		try {
			cO[e] = {
				...await lO[e](),
				receivedAt: Date.now()
			}, e === "state" && (cO.error = "");
		} catch (t) {
			e === "state" && (cO.error = t.message);
		} finally {
			uO.delete(e), cO.now = Date.now();
		}
	}
}
var fO = [];
function pO() {
	if (fO.length) return;
	let e = (e, t) => {
		dO(e), fO.push(setInterval(() => {
			document.hidden || dO(e);
		}, t));
	};
	e("state", 5e3), e("diag", 1e4), e("inspection", 1e4), e("packets", 1e4);
}
function mO() {
	fO.forEach(clearInterval), fO = [];
}
async function hO(e, t = {}) {
	try {
		let n = await YD(e, t);
		return ZD(n.message || "Saved.", "success"), await dO("state"), n;
	} catch (e) {
		return ZD(e.message, "error"), null;
	}
}
var gO = (e) => cO.state?.services?.[e], _O = (e) => !!(gO(e)?.running || gO(e)?.external), vO = { value: () => {} };
function yO() {
	for (var e = 0, t = arguments.length, n = {}, r; e < t; ++e) {
		if (!(r = arguments[e] + "") || r in n || /[\s.]/.test(r)) throw Error("illegal type: " + r);
		n[r] = [];
	}
	return new bO(n);
}
function bO(e) {
	this._ = e;
}
function xO(e, t) {
	return e.trim().split(/^|\s+/).map(function(e) {
		var n = "", r = e.indexOf(".");
		if (r >= 0 && (n = e.slice(r + 1), e = e.slice(0, r)), e && !t.hasOwnProperty(e)) throw Error("unknown type: " + e);
		return {
			type: e,
			name: n
		};
	});
}
bO.prototype = yO.prototype = {
	constructor: bO,
	on: function(e, t) {
		var n = this._, r = xO(e + "", n), i, a = -1, o = r.length;
		if (arguments.length < 2) {
			for (; ++a < o;) if ((i = (e = r[a]).type) && (i = SO(n[i], e.name))) return i;
		} else {
			if (t != null && typeof t != "function") throw Error("invalid callback: " + t);
			for (; ++a < o;) if (i = (e = r[a]).type) n[i] = CO(n[i], e.name, t);
			else if (t == null) for (i in n) n[i] = CO(n[i], e.name, null);
			return this;
		}
	},
	copy: function() {
		var e = {}, t = this._;
		for (var n in t) e[n] = t[n].slice();
		return new bO(e);
	},
	call: function(e, t) {
		if ((i = arguments.length - 2) > 0) for (var n = Array(i), r = 0, i, a; r < i; ++r) n[r] = arguments[r + 2];
		if (!this._.hasOwnProperty(e)) throw Error("unknown type: " + e);
		for (a = this._[e], r = 0, i = a.length; r < i; ++r) a[r].value.apply(t, n);
	},
	apply: function(e, t, n) {
		if (!this._.hasOwnProperty(e)) throw Error("unknown type: " + e);
		for (var r = this._[e], i = 0, a = r.length; i < a; ++i) r[i].value.apply(t, n);
	}
};
function SO(e, t) {
	for (var n = 0, r = e.length, i; n < r; ++n) if ((i = e[n]).name === t) return i.value;
}
function CO(e, t, n) {
	for (var r = 0, i = e.length; r < i; ++r) if (e[r].name === t) {
		e[r] = vO, e = e.slice(0, r).concat(e.slice(r + 1));
		break;
	}
	return n != null && e.push({
		name: t,
		value: n
	}), e;
}
var wO = {
	svg: "http://www.w3.org/2000/svg",
	xhtml: "http://www.w3.org/1999/xhtml",
	xlink: "http://www.w3.org/1999/xlink",
	xml: "http://www.w3.org/XML/1998/namespace",
	xmlns: "http://www.w3.org/2000/xmlns/"
};
// node_modules/d3-selection/src/namespace.js
function TO(e) {
	var t = e += "", n = t.indexOf(":");
	return n >= 0 && (t = e.slice(0, n)) !== "xmlns" && (e = e.slice(n + 1)), wO.hasOwnProperty(t) ? {
		space: wO[t],
		local: e
	} : e;
}
// node_modules/d3-selection/src/creator.js
function EO(e) {
	return function() {
		var t = this.ownerDocument, n = this.namespaceURI;
		return n === "http://www.w3.org/1999/xhtml" && t.documentElement.namespaceURI === "http://www.w3.org/1999/xhtml" ? t.createElement(e) : t.createElementNS(n, e);
	};
}
function DO(e) {
	return function() {
		return this.ownerDocument.createElementNS(e.space, e.local);
	};
}
function OO(e) {
	var t = TO(e);
	return (t.local ? DO : EO)(t);
}
// node_modules/d3-selection/src/selector.js
function kO() {}
function AO(e) {
	return e == null ? kO : function() {
		return this.querySelector(e);
	};
}
// node_modules/d3-selection/src/selection/select.js
function jO(e) {
	typeof e != "function" && (e = AO(e));
	for (var t = this._groups, n = t.length, r = Array(n), i = 0; i < n; ++i) for (var a = t[i], o = a.length, s = r[i] = Array(o), c, l, u = 0; u < o; ++u) (c = a[u]) && (l = e.call(c, c.__data__, u, a)) && ("__data__" in c && (l.__data__ = c.__data__), s[u] = l);
	return new yA(r, this._parents);
}
// node_modules/d3-selection/src/array.js
function MO(e) {
	return e == null ? [] : Array.isArray(e) ? e : Array.from(e);
}
// node_modules/d3-selection/src/selectorAll.js
function NO() {
	return [];
}
function PO(e) {
	return e == null ? NO : function() {
		return this.querySelectorAll(e);
	};
}
// node_modules/d3-selection/src/selection/selectAll.js
function FO(e) {
	return function() {
		return MO(e.apply(this, arguments));
	};
}
function IO(e) {
	e = typeof e == "function" ? FO(e) : PO(e);
	for (var t = this._groups, n = t.length, r = [], i = [], a = 0; a < n; ++a) for (var o = t[a], s = o.length, c, l = 0; l < s; ++l) (c = o[l]) && (r.push(e.call(c, c.__data__, l, o)), i.push(c));
	return new yA(r, i);
}
// node_modules/d3-selection/src/matcher.js
function LO(e) {
	return function() {
		return this.matches(e);
	};
}
function RO(e) {
	return function(t) {
		return t.matches(e);
	};
}
// node_modules/d3-selection/src/selection/selectChild.js
var zO = Array.prototype.find;
function BO(e) {
	return function() {
		return zO.call(this.children, e);
	};
}
function VO() {
	return this.firstElementChild;
}
function HO(e) {
	return this.select(e == null ? VO : BO(typeof e == "function" ? e : RO(e)));
}
// node_modules/d3-selection/src/selection/selectChildren.js
var UO = Array.prototype.filter;
function WO() {
	return Array.from(this.children);
}
function GO(e) {
	return function() {
		return UO.call(this.children, e);
	};
}
function KO(e) {
	return this.selectAll(e == null ? WO : GO(typeof e == "function" ? e : RO(e)));
}
// node_modules/d3-selection/src/selection/filter.js
function qO(e) {
	typeof e != "function" && (e = LO(e));
	for (var t = this._groups, n = t.length, r = Array(n), i = 0; i < n; ++i) for (var a = t[i], o = a.length, s = r[i] = [], c, l = 0; l < o; ++l) (c = a[l]) && e.call(c, c.__data__, l, a) && s.push(c);
	return new yA(r, this._parents);
}
// node_modules/d3-selection/src/selection/sparse.js
function JO(e) {
	return Array(e.length);
}
// node_modules/d3-selection/src/selection/enter.js
function YO() {
	return new yA(this._enter || this._groups.map(JO), this._parents);
}
function XO(e, t) {
	this.ownerDocument = e.ownerDocument, this.namespaceURI = e.namespaceURI, this._next = null, this._parent = e, this.__data__ = t;
}
XO.prototype = {
	constructor: XO,
	appendChild: function(e) {
		return this._parent.insertBefore(e, this._next);
	},
	insertBefore: function(e, t) {
		return this._parent.insertBefore(e, t);
	},
	querySelector: function(e) {
		return this._parent.querySelector(e);
	},
	querySelectorAll: function(e) {
		return this._parent.querySelectorAll(e);
	}
};
// node_modules/d3-selection/src/constant.js
function ZO(e) {
	return function() {
		return e;
	};
}
// node_modules/d3-selection/src/selection/data.js
function QO(e, t, n, r, i, a) {
	for (var o = 0, s, c = t.length, l = a.length; o < l; ++o) (s = t[o]) ? (s.__data__ = a[o], r[o] = s) : n[o] = new XO(e, a[o]);
	for (; o < c; ++o) (s = t[o]) && (i[o] = s);
}
function $O(e, t, n, r, i, a, o) {
	var s, c, l = /* @__PURE__ */ new Map(), u = t.length, d = a.length, f = Array(u), p;
	for (s = 0; s < u; ++s) (c = t[s]) && (f[s] = p = o.call(c, c.__data__, s, t) + "", l.has(p) ? i[s] = c : l.set(p, c));
	for (s = 0; s < d; ++s) p = o.call(e, a[s], s, a) + "", (c = l.get(p)) ? (r[s] = c, c.__data__ = a[s], l.delete(p)) : n[s] = new XO(e, a[s]);
	for (s = 0; s < u; ++s) (c = t[s]) && l.get(f[s]) === c && (i[s] = c);
}
function ek(e) {
	return e.__data__;
}
function tk(e, t) {
	if (!arguments.length) return Array.from(this, ek);
	var n = t ? $O : QO, r = this._parents, i = this._groups;
	typeof e != "function" && (e = ZO(e));
	for (var a = i.length, o = Array(a), s = Array(a), c = Array(a), l = 0; l < a; ++l) {
		var u = r[l], d = i[l], f = d.length, p = nk(e.call(u, u && u.__data__, l, r)), m = p.length, h = s[l] = Array(m), g = o[l] = Array(m);
		n(u, d, h, g, c[l] = Array(f), p, t);
		for (var _ = 0, v = 0, y, b; _ < m; ++_) if (y = h[_]) {
			for (_ >= v && (v = _ + 1); !(b = g[v]) && ++v < m;);
			y._next = b || null;
		}
	}
	return o = new yA(o, r), o._enter = s, o._exit = c, o;
}
function nk(e) {
	return typeof e == "object" && "length" in e ? e : Array.from(e);
}
// node_modules/d3-selection/src/selection/exit.js
function rk() {
	return new yA(this._exit || this._groups.map(JO), this._parents);
}
// node_modules/d3-selection/src/selection/join.js
function ik(e, t, n) {
	var r = this.enter(), i = this, a = this.exit();
	return typeof e == "function" ? (r = e(r), r &&= r.selection()) : r = r.append(e + ""), t != null && (i = t(i), i &&= i.selection()), n == null ? a.remove() : n(a), r && i ? r.merge(i).order() : i;
}
// node_modules/d3-selection/src/selection/merge.js
function ak(e) {
	for (var t = e.selection ? e.selection() : e, n = this._groups, r = t._groups, i = n.length, a = r.length, o = Math.min(i, a), s = Array(i), c = 0; c < o; ++c) for (var l = n[c], u = r[c], d = l.length, f = s[c] = Array(d), p, m = 0; m < d; ++m) (p = l[m] || u[m]) && (f[m] = p);
	for (; c < i; ++c) s[c] = n[c];
	return new yA(s, this._parents);
}
// node_modules/d3-selection/src/selection/order.js
function ok() {
	for (var e = this._groups, t = -1, n = e.length; ++t < n;) for (var r = e[t], i = r.length - 1, a = r[i], o; --i >= 0;) (o = r[i]) && (a && o.compareDocumentPosition(a) ^ 4 && a.parentNode.insertBefore(o, a), a = o);
	return this;
}
// node_modules/d3-selection/src/selection/sort.js
function sk(e) {
	e ||= ck;
	function t(t, n) {
		return t && n ? e(t.__data__, n.__data__) : !t - !n;
	}
	for (var n = this._groups, r = n.length, i = Array(r), a = 0; a < r; ++a) {
		for (var o = n[a], s = o.length, c = i[a] = Array(s), l, u = 0; u < s; ++u) (l = o[u]) && (c[u] = l);
		c.sort(t);
	}
	return new yA(i, this._parents).order();
}
function ck(e, t) {
	return e < t ? -1 : e > t ? 1 : e >= t ? 0 : NaN;
}
// node_modules/d3-selection/src/selection/call.js
function lk() {
	var e = arguments[0];
	return arguments[0] = this, e.apply(null, arguments), this;
}
// node_modules/d3-selection/src/selection/nodes.js
function uk() {
	return Array.from(this);
}
// node_modules/d3-selection/src/selection/node.js
function dk() {
	for (var e = this._groups, t = 0, n = e.length; t < n; ++t) for (var r = e[t], i = 0, a = r.length; i < a; ++i) {
		var o = r[i];
		if (o) return o;
	}
	return null;
}
// node_modules/d3-selection/src/selection/size.js
function fk() {
	let e = 0;
	for (let t of this) ++e;
	return e;
}
// node_modules/d3-selection/src/selection/empty.js
function pk() {
	return !this.node();
}
// node_modules/d3-selection/src/selection/each.js
function mk(e) {
	for (var t = this._groups, n = 0, r = t.length; n < r; ++n) for (var i = t[n], a = 0, o = i.length, s; a < o; ++a) (s = i[a]) && e.call(s, s.__data__, a, i);
	return this;
}
// node_modules/d3-selection/src/selection/attr.js
function hk(e) {
	return function() {
		this.removeAttribute(e);
	};
}
function gk(e) {
	return function() {
		this.removeAttributeNS(e.space, e.local);
	};
}
function _k(e, t) {
	return function() {
		this.setAttribute(e, t);
	};
}
function vk(e, t) {
	return function() {
		this.setAttributeNS(e.space, e.local, t);
	};
}
function yk(e, t) {
	return function() {
		var n = t.apply(this, arguments);
		n == null ? this.removeAttribute(e) : this.setAttribute(e, n);
	};
}
function bk(e, t) {
	return function() {
		var n = t.apply(this, arguments);
		n == null ? this.removeAttributeNS(e.space, e.local) : this.setAttributeNS(e.space, e.local, n);
	};
}
function xk(e, t) {
	var n = TO(e);
	if (arguments.length < 2) {
		var r = this.node();
		return n.local ? r.getAttributeNS(n.space, n.local) : r.getAttribute(n);
	}
	return this.each((t == null ? n.local ? gk : hk : typeof t == "function" ? n.local ? bk : yk : n.local ? vk : _k)(n, t));
}
// node_modules/d3-selection/src/window.js
function Sk(e) {
	return e.ownerDocument && e.ownerDocument.defaultView || e.document && e || e.defaultView;
}
// node_modules/d3-selection/src/selection/style.js
function Ck(e) {
	return function() {
		this.style.removeProperty(e);
	};
}
function wk(e, t, n) {
	return function() {
		this.style.setProperty(e, t, n);
	};
}
function Tk(e, t, n) {
	return function() {
		var r = t.apply(this, arguments);
		r == null ? this.style.removeProperty(e) : this.style.setProperty(e, r, n);
	};
}
function Ek(e, t, n) {
	return arguments.length > 1 ? this.each((t == null ? Ck : typeof t == "function" ? Tk : wk)(e, t, n ?? "")) : Dk(this.node(), e);
}
function Dk(e, t) {
	return e.style.getPropertyValue(t) || Sk(e).getComputedStyle(e, null).getPropertyValue(t);
}
// node_modules/d3-selection/src/selection/property.js
function Ok(e) {
	return function() {
		delete this[e];
	};
}
function kk(e, t) {
	return function() {
		this[e] = t;
	};
}
function Ak(e, t) {
	return function() {
		var n = t.apply(this, arguments);
		n == null ? delete this[e] : this[e] = n;
	};
}
function jk(e, t) {
	return arguments.length > 1 ? this.each((t == null ? Ok : typeof t == "function" ? Ak : kk)(e, t)) : this.node()[e];
}
// node_modules/d3-selection/src/selection/classed.js
function Mk(e) {
	return e.trim().split(/^|\s+/);
}
function Nk(e) {
	return e.classList || new Pk(e);
}
function Pk(e) {
	this._node = e, this._names = Mk(e.getAttribute("class") || "");
}
Pk.prototype = {
	add: function(e) {
		this._names.indexOf(e) < 0 && (this._names.push(e), this._node.setAttribute("class", this._names.join(" ")));
	},
	remove: function(e) {
		var t = this._names.indexOf(e);
		t >= 0 && (this._names.splice(t, 1), this._node.setAttribute("class", this._names.join(" ")));
	},
	contains: function(e) {
		return this._names.indexOf(e) >= 0;
	}
};
function Fk(e, t) {
	for (var n = Nk(e), r = -1, i = t.length; ++r < i;) n.add(t[r]);
}
function Ik(e, t) {
	for (var n = Nk(e), r = -1, i = t.length; ++r < i;) n.remove(t[r]);
}
function Lk(e) {
	return function() {
		Fk(this, e);
	};
}
function Rk(e) {
	return function() {
		Ik(this, e);
	};
}
function zk(e, t) {
	return function() {
		(t.apply(this, arguments) ? Fk : Ik)(this, e);
	};
}
function Bk(e, t) {
	var n = Mk(e + "");
	if (arguments.length < 2) {
		for (var r = Nk(this.node()), i = -1, a = n.length; ++i < a;) if (!r.contains(n[i])) return !1;
		return !0;
	}
	return this.each((typeof t == "function" ? zk : t ? Lk : Rk)(n, t));
}
// node_modules/d3-selection/src/selection/text.js
function Vk() {
	this.textContent = "";
}
function Hk(e) {
	return function() {
		this.textContent = e;
	};
}
function Uk(e) {
	return function() {
		var t = e.apply(this, arguments);
		this.textContent = t ?? "";
	};
}
function Wk(e) {
	return arguments.length ? this.each(e == null ? Vk : (typeof e == "function" ? Uk : Hk)(e)) : this.node().textContent;
}
// node_modules/d3-selection/src/selection/html.js
function Gk() {
	this.innerHTML = "";
}
function Kk(e) {
	return function() {
		this.innerHTML = e;
	};
}
function qk(e) {
	return function() {
		var t = e.apply(this, arguments);
		this.innerHTML = t ?? "";
	};
}
function Jk(e) {
	return arguments.length ? this.each(e == null ? Gk : (typeof e == "function" ? qk : Kk)(e)) : this.node().innerHTML;
}
// node_modules/d3-selection/src/selection/raise.js
function Yk() {
	this.nextSibling && this.parentNode.appendChild(this);
}
function Xk() {
	return this.each(Yk);
}
// node_modules/d3-selection/src/selection/lower.js
function Zk() {
	this.previousSibling && this.parentNode.insertBefore(this, this.parentNode.firstChild);
}
function Qk() {
	return this.each(Zk);
}
// node_modules/d3-selection/src/selection/append.js
function $k(e) {
	var t = typeof e == "function" ? e : OO(e);
	return this.select(function() {
		return this.appendChild(t.apply(this, arguments));
	});
}
// node_modules/d3-selection/src/selection/insert.js
function eA() {
	return null;
}
function tA(e, t) {
	var n = typeof e == "function" ? e : OO(e), r = t == null ? eA : typeof t == "function" ? t : AO(t);
	return this.select(function() {
		return this.insertBefore(n.apply(this, arguments), r.apply(this, arguments) || null);
	});
}
// node_modules/d3-selection/src/selection/remove.js
function nA() {
	var e = this.parentNode;
	e && e.removeChild(this);
}
function rA() {
	return this.each(nA);
}
// node_modules/d3-selection/src/selection/clone.js
function iA() {
	var e = this.cloneNode(!1), t = this.parentNode;
	return t ? t.insertBefore(e, this.nextSibling) : e;
}
function aA() {
	var e = this.cloneNode(!0), t = this.parentNode;
	return t ? t.insertBefore(e, this.nextSibling) : e;
}
function oA(e) {
	return this.select(e ? aA : iA);
}
// node_modules/d3-selection/src/selection/datum.js
function sA(e) {
	return arguments.length ? this.property("__data__", e) : this.node().__data__;
}
// node_modules/d3-selection/src/selection/on.js
function cA(e) {
	return function(t) {
		e.call(this, t, this.__data__);
	};
}
function lA(e) {
	return e.trim().split(/^|\s+/).map(function(e) {
		var t = "", n = e.indexOf(".");
		return n >= 0 && (t = e.slice(n + 1), e = e.slice(0, n)), {
			type: e,
			name: t
		};
	});
}
function uA(e) {
	return function() {
		var t = this.__on;
		if (t) {
			for (var n = 0, r = -1, i = t.length, a; n < i; ++n) a = t[n], (!e.type || a.type === e.type) && a.name === e.name ? this.removeEventListener(a.type, a.listener, a.options) : t[++r] = a;
			++r ? t.length = r : delete this.__on;
		}
	};
}
function dA(e, t, n) {
	return function() {
		var r = this.__on, i, a = cA(t);
		if (r) {
			for (var o = 0, s = r.length; o < s; ++o) if ((i = r[o]).type === e.type && i.name === e.name) {
				this.removeEventListener(i.type, i.listener, i.options), this.addEventListener(i.type, i.listener = a, i.options = n), i.value = t;
				return;
			}
		}
		this.addEventListener(e.type, a, n), i = {
			type: e.type,
			name: e.name,
			value: t,
			listener: a,
			options: n
		}, r ? r.push(i) : this.__on = [i];
	};
}
function fA(e, t, n) {
	var r = lA(e + ""), i, a = r.length, o;
	if (arguments.length < 2) {
		var s = this.node().__on;
		if (s) {
			for (var c = 0, l = s.length, u; c < l; ++c) for (i = 0, u = s[c]; i < a; ++i) if ((o = r[i]).type === u.type && o.name === u.name) return u.value;
		}
	} else {
		for (s = t ? dA : uA, i = 0; i < a; ++i) this.each(s(r[i], t, n));
		return this;
	}
}
// node_modules/d3-selection/src/selection/dispatch.js
function pA(e, t, n) {
	var r = Sk(e), i = r.CustomEvent;
	typeof i == "function" ? i = new i(t, n) : (i = r.document.createEvent("Event"), n ? (i.initEvent(t, n.bubbles, n.cancelable), i.detail = n.detail) : i.initEvent(t, !1, !1)), e.dispatchEvent(i);
}
function mA(e, t) {
	return function() {
		return pA(this, e, t);
	};
}
function hA(e, t) {
	return function() {
		return pA(this, e, t.apply(this, arguments));
	};
}
function gA(e, t) {
	return this.each((typeof t == "function" ? hA : mA)(e, t));
}
// node_modules/d3-selection/src/selection/iterator.js
function* _A() {
	for (var e = this._groups, t = 0, n = e.length; t < n; ++t) for (var r = e[t], i = 0, a = r.length, o; i < a; ++i) (o = r[i]) && (yield o);
}
// node_modules/d3-selection/src/selection/index.js
var vA = [null];
function yA(e, t) {
	this._groups = e, this._parents = t;
}
function bA() {
	return new yA([[document.documentElement]], vA);
}
function xA() {
	return this;
}
yA.prototype = bA.prototype = {
	constructor: yA,
	select: jO,
	selectAll: IO,
	selectChild: HO,
	selectChildren: KO,
	filter: qO,
	data: tk,
	enter: YO,
	exit: rk,
	join: ik,
	merge: ak,
	selection: xA,
	order: ok,
	sort: sk,
	call: lk,
	nodes: uk,
	node: dk,
	size: fk,
	empty: pk,
	each: mk,
	attr: xk,
	style: Ek,
	property: jk,
	classed: Bk,
	text: Wk,
	html: Jk,
	raise: Xk,
	lower: Qk,
	append: $k,
	insert: tA,
	remove: rA,
	clone: oA,
	datum: sA,
	on: fA,
	dispatch: gA,
	[Symbol.iterator]: _A
};
// node_modules/d3-selection/src/select.js
function SA(e) {
	return typeof e == "string" ? new yA([[document.querySelector(e)]], [document.documentElement]) : new yA([[e]], vA);
}
// node_modules/d3-selection/src/sourceEvent.js
function CA(e) {
	let t;
	for (; t = e.sourceEvent;) e = t;
	return e;
}
// node_modules/d3-selection/src/pointer.js
function wA(e, t) {
	if (e = CA(e), t === void 0 && (t = e.currentTarget), t) {
		var n = t.ownerSVGElement || t;
		if (n.createSVGPoint) {
			var r = n.createSVGPoint();
			return r.x = e.clientX, r.y = e.clientY, r = r.matrixTransform(t.getScreenCTM().inverse()), [r.x, r.y];
		}
		if (t.getBoundingClientRect) {
			var i = t.getBoundingClientRect();
			return [e.clientX - i.left - t.clientLeft, e.clientY - i.top - t.clientTop];
		}
	}
	return [e.pageX, e.pageY];
}
// node_modules/d3-drag/src/noevent.js
var TA = { passive: !1 }, EA = {
	capture: !0,
	passive: !1
};
function DA(e) {
	e.stopImmediatePropagation();
}
function OA(e) {
	e.preventDefault(), e.stopImmediatePropagation();
}
// node_modules/d3-drag/src/nodrag.js
function kA(e) {
	var t = e.document.documentElement, n = SA(e).on("dragstart.drag", OA, EA);
	"onselectstart" in t ? n.on("selectstart.drag", OA, EA) : (t.__noselect = t.style.MozUserSelect, t.style.MozUserSelect = "none");
}
function AA(e, t) {
	var n = e.document.documentElement, r = SA(e).on("dragstart.drag", null);
	t && (r.on("click.drag", OA, EA), setTimeout(function() {
		r.on("click.drag", null);
	}, 0)), "onselectstart" in n ? r.on("selectstart.drag", null) : (n.style.MozUserSelect = n.__noselect, delete n.__noselect);
}
// node_modules/d3-drag/src/constant.js
var jA = (e) => () => e;
// node_modules/d3-drag/src/event.js
function MA(e, { sourceEvent: t, subject: n, target: r, identifier: i, active: a, x: o, y: s, dx: c, dy: l, dispatch: u }) {
	Object.defineProperties(this, {
		type: {
			value: e,
			enumerable: !0,
			configurable: !0
		},
		sourceEvent: {
			value: t,
			enumerable: !0,
			configurable: !0
		},
		subject: {
			value: n,
			enumerable: !0,
			configurable: !0
		},
		target: {
			value: r,
			enumerable: !0,
			configurable: !0
		},
		identifier: {
			value: i,
			enumerable: !0,
			configurable: !0
		},
		active: {
			value: a,
			enumerable: !0,
			configurable: !0
		},
		x: {
			value: o,
			enumerable: !0,
			configurable: !0
		},
		y: {
			value: s,
			enumerable: !0,
			configurable: !0
		},
		dx: {
			value: c,
			enumerable: !0,
			configurable: !0
		},
		dy: {
			value: l,
			enumerable: !0,
			configurable: !0
		},
		_: { value: u }
	});
}
MA.prototype.on = function() {
	var e = this._.on.apply(this._, arguments);
	return e === this._ ? this : e;
};
// node_modules/d3-drag/src/drag.js
function NA(e) {
	return !e.ctrlKey && !e.button;
}
function PA() {
	return this.parentNode;
}
function FA(e, t) {
	return t ?? {
		x: e.x,
		y: e.y
	};
}
function IA() {
	return navigator.maxTouchPoints || "ontouchstart" in this;
}
function LA() {
	var e = NA, t = PA, n = FA, r = IA, i = {}, a = yO("start", "drag", "end"), o = 0, s, c, l, u, d = 0;
	function f(e) {
		e.on("mousedown.drag", p).filter(r).on("touchstart.drag", g).on("touchmove.drag", _, TA).on("touchend.drag touchcancel.drag", v).style("touch-action", "none").style("-webkit-tap-highlight-color", "rgba(0,0,0,0)");
	}
	function p(n, r) {
		if (!u && e.call(this, n, r)) {
			var i = y(this, t.call(this, n, r), n, r, "mouse");
			i && (SA(n.view).on("mousemove.drag", m, EA).on("mouseup.drag", h, EA), kA(n.view), DA(n), l = !1, s = n.clientX, c = n.clientY, i("start", n));
		}
	}
	function m(e) {
		if (OA(e), !l) {
			var t = e.clientX - s, n = e.clientY - c;
			l = t * t + n * n > d;
		}
		i.mouse("drag", e);
	}
	function h(e) {
		SA(e.view).on("mousemove.drag mouseup.drag", null), AA(e.view, l), OA(e), i.mouse("end", e);
	}
	function g(n, r) {
		if (e.call(this, n, r)) for (var i = n.changedTouches, a = t.call(this, n, r), o = i.length, s = 0, c; s < o; ++s) (c = y(this, a, n, r, i[s].identifier, i[s])) && (DA(n), c("start", n, i[s]));
	}
	function _(e) {
		for (var t = e.changedTouches, n = t.length, r = 0, a; r < n; ++r) (a = i[t[r].identifier]) && (OA(e), a("drag", e, t[r]));
	}
	function v(e) {
		var t = e.changedTouches, n = t.length, r, a;
		for (u && clearTimeout(u), u = setTimeout(function() {
			u = null;
		}, 500), r = 0; r < n; ++r) (a = i[t[r].identifier]) && (DA(e), a("end", e, t[r]));
	}
	function y(e, t, r, s, c, l) {
		var u = a.copy(), d = wA(l || r, t), p, m, h;
		if ((h = n.call(e, new MA("beforestart", {
			sourceEvent: r,
			target: f,
			identifier: c,
			active: o,
			x: d[0],
			y: d[1],
			dx: 0,
			dy: 0,
			dispatch: u
		}), s)) != null) return p = h.x - d[0] || 0, m = h.y - d[1] || 0, function n(r, a, l) {
			var g = d, _;
			switch (r) {
				case "start":
					i[c] = n, _ = o++;
					break;
				case "end": delete i[c], --o;
				case "drag": d = wA(l || a, t), _ = o;
			}
			u.call(r, e, new MA(r, {
				sourceEvent: a,
				subject: h,
				target: f,
				identifier: c,
				active: _,
				x: d[0] + p,
				y: d[1] + m,
				dx: d[0] - g[0],
				dy: d[1] - g[1],
				dispatch: u
			}), s);
		};
	}
	return f.filter = function(t) {
		return arguments.length ? (e = typeof t == "function" ? t : jA(!!t), f) : e;
	}, f.container = function(e) {
		return arguments.length ? (t = typeof e == "function" ? e : jA(e), f) : t;
	}, f.subject = function(e) {
		return arguments.length ? (n = typeof e == "function" ? e : jA(e), f) : n;
	}, f.touchable = function(e) {
		return arguments.length ? (r = typeof e == "function" ? e : jA(!!e), f) : r;
	}, f.on = function() {
		var e = a.on.apply(a, arguments);
		return e === a ? f : e;
	}, f.clickDistance = function(e) {
		return arguments.length ? (d = (e = +e) * e, f) : Math.sqrt(d);
	}, f;
}
// node_modules/d3-color/src/define.js
function RA(e, t, n) {
	e.prototype = t.prototype = n, n.constructor = e;
}
function zA(e, t) {
	var n = Object.create(e.prototype);
	for (var r in t) n[r] = t[r];
	return n;
}
// node_modules/d3-color/src/color.js
function BA() {}
var VA = .7, HA = 1 / VA, UA = "\\s*([+-]?\\d+)\\s*", WA = "\\s*([+-]?(?:\\d*\\.)?\\d+(?:[eE][+-]?\\d+)?)\\s*", GA = "\\s*([+-]?(?:\\d*\\.)?\\d+(?:[eE][+-]?\\d+)?)%\\s*", KA = /^#([0-9a-f]{3,8})$/, qA = RegExp(`^rgb\\(${UA},${UA},${UA}\\)$`), JA = RegExp(`^rgb\\(${GA},${GA},${GA}\\)$`), YA = RegExp(`^rgba\\(${UA},${UA},${UA},${WA}\\)$`), XA = RegExp(`^rgba\\(${GA},${GA},${GA},${WA}\\)$`), ZA = RegExp(`^hsl\\(${WA},${GA},${GA}\\)$`), QA = RegExp(`^hsla\\(${WA},${GA},${GA},${WA}\\)$`), $A = {
	aliceblue: 15792383,
	antiquewhite: 16444375,
	aqua: 65535,
	aquamarine: 8388564,
	azure: 15794175,
	beige: 16119260,
	bisque: 16770244,
	black: 0,
	blanchedalmond: 16772045,
	blue: 255,
	blueviolet: 9055202,
	brown: 10824234,
	burlywood: 14596231,
	cadetblue: 6266528,
	chartreuse: 8388352,
	chocolate: 13789470,
	coral: 16744272,
	cornflowerblue: 6591981,
	cornsilk: 16775388,
	crimson: 14423100,
	cyan: 65535,
	darkblue: 139,
	darkcyan: 35723,
	darkgoldenrod: 12092939,
	darkgray: 11119017,
	darkgreen: 25600,
	darkgrey: 11119017,
	darkkhaki: 12433259,
	darkmagenta: 9109643,
	darkolivegreen: 5597999,
	darkorange: 16747520,
	darkorchid: 10040012,
	darkred: 9109504,
	darksalmon: 15308410,
	darkseagreen: 9419919,
	darkslateblue: 4734347,
	darkslategray: 3100495,
	darkslategrey: 3100495,
	darkturquoise: 52945,
	darkviolet: 9699539,
	deeppink: 16716947,
	deepskyblue: 49151,
	dimgray: 6908265,
	dimgrey: 6908265,
	dodgerblue: 2003199,
	firebrick: 11674146,
	floralwhite: 16775920,
	forestgreen: 2263842,
	fuchsia: 16711935,
	gainsboro: 14474460,
	ghostwhite: 16316671,
	gold: 16766720,
	goldenrod: 14329120,
	gray: 8421504,
	green: 32768,
	greenyellow: 11403055,
	grey: 8421504,
	honeydew: 15794160,
	hotpink: 16738740,
	indianred: 13458524,
	indigo: 4915330,
	ivory: 16777200,
	khaki: 15787660,
	lavender: 15132410,
	lavenderblush: 16773365,
	lawngreen: 8190976,
	lemonchiffon: 16775885,
	lightblue: 11393254,
	lightcoral: 15761536,
	lightcyan: 14745599,
	lightgoldenrodyellow: 16448210,
	lightgray: 13882323,
	lightgreen: 9498256,
	lightgrey: 13882323,
	lightpink: 16758465,
	lightsalmon: 16752762,
	lightseagreen: 2142890,
	lightskyblue: 8900346,
	lightslategray: 7833753,
	lightslategrey: 7833753,
	lightsteelblue: 11584734,
	lightyellow: 16777184,
	lime: 65280,
	limegreen: 3329330,
	linen: 16445670,
	magenta: 16711935,
	maroon: 8388608,
	mediumaquamarine: 6737322,
	mediumblue: 205,
	mediumorchid: 12211667,
	mediumpurple: 9662683,
	mediumseagreen: 3978097,
	mediumslateblue: 8087790,
	mediumspringgreen: 64154,
	mediumturquoise: 4772300,
	mediumvioletred: 13047173,
	midnightblue: 1644912,
	mintcream: 16121850,
	mistyrose: 16770273,
	moccasin: 16770229,
	navajowhite: 16768685,
	navy: 128,
	oldlace: 16643558,
	olive: 8421376,
	olivedrab: 7048739,
	orange: 16753920,
	orangered: 16729344,
	orchid: 14315734,
	palegoldenrod: 15657130,
	palegreen: 10025880,
	paleturquoise: 11529966,
	palevioletred: 14381203,
	papayawhip: 16773077,
	peachpuff: 16767673,
	peru: 13468991,
	pink: 16761035,
	plum: 14524637,
	powderblue: 11591910,
	purple: 8388736,
	rebeccapurple: 6697881,
	red: 16711680,
	rosybrown: 12357519,
	royalblue: 4286945,
	saddlebrown: 9127187,
	salmon: 16416882,
	sandybrown: 16032864,
	seagreen: 3050327,
	seashell: 16774638,
	sienna: 10506797,
	silver: 12632256,
	skyblue: 8900331,
	slateblue: 6970061,
	slategray: 7372944,
	slategrey: 7372944,
	snow: 16775930,
	springgreen: 65407,
	steelblue: 4620980,
	tan: 13808780,
	teal: 32896,
	thistle: 14204888,
	tomato: 16737095,
	turquoise: 4251856,
	violet: 15631086,
	wheat: 16113331,
	white: 16777215,
	whitesmoke: 16119285,
	yellow: 16776960,
	yellowgreen: 10145074
};
RA(BA, ij, {
	copy(e) {
		return Object.assign(new this.constructor(), this, e);
	},
	displayable() {
		return this.rgb().displayable();
	},
	hex: ej,
	formatHex: ej,
	formatHex8: tj,
	formatHsl: nj,
	formatRgb: rj,
	toString: rj
});
function ej() {
	return this.rgb().formatHex();
}
function tj() {
	return this.rgb().formatHex8();
}
function nj() {
	return _j(this).formatHsl();
}
function rj() {
	return this.rgb().formatRgb();
}
function ij(e) {
	var t, n;
	return e = (e + "").trim().toLowerCase(), (t = KA.exec(e)) ? (n = t[1].length, t = parseInt(t[1], 16), n === 6 ? aj(t) : n === 3 ? new lj(t >> 8 & 15 | t >> 4 & 240, t >> 4 & 15 | t & 240, (t & 15) << 4 | t & 15, 1) : n === 8 ? oj(t >> 24 & 255, t >> 16 & 255, t >> 8 & 255, (t & 255) / 255) : n === 4 ? oj(t >> 12 & 15 | t >> 8 & 240, t >> 8 & 15 | t >> 4 & 240, t >> 4 & 15 | t & 240, ((t & 15) << 4 | t & 15) / 255) : null) : (t = qA.exec(e)) ? new lj(t[1], t[2], t[3], 1) : (t = JA.exec(e)) ? new lj(t[1] * 255 / 100, t[2] * 255 / 100, t[3] * 255 / 100, 1) : (t = YA.exec(e)) ? oj(t[1], t[2], t[3], t[4]) : (t = XA.exec(e)) ? oj(t[1] * 255 / 100, t[2] * 255 / 100, t[3] * 255 / 100, t[4]) : (t = ZA.exec(e)) ? gj(t[1], t[2] / 100, t[3] / 100, 1) : (t = QA.exec(e)) ? gj(t[1], t[2] / 100, t[3] / 100, t[4]) : $A.hasOwnProperty(e) ? aj($A[e]) : e === "transparent" ? new lj(NaN, NaN, NaN, 0) : null;
}
function aj(e) {
	return new lj(e >> 16 & 255, e >> 8 & 255, e & 255, 1);
}
function oj(e, t, n, r) {
	return r <= 0 && (e = t = n = NaN), new lj(e, t, n, r);
}
function sj(e) {
	return e instanceof BA || (e = ij(e)), e ? (e = e.rgb(), new lj(e.r, e.g, e.b, e.opacity)) : new lj();
}
function cj(e, t, n, r) {
	return arguments.length === 1 ? sj(e) : new lj(e, t, n, r ?? 1);
}
function lj(e, t, n, r) {
	this.r = +e, this.g = +t, this.b = +n, this.opacity = +r;
}
RA(lj, cj, zA(BA, {
	brighter(e) {
		return e = e == null ? HA : HA ** +e, new lj(this.r * e, this.g * e, this.b * e, this.opacity);
	},
	darker(e) {
		return e = e == null ? VA : VA ** +e, new lj(this.r * e, this.g * e, this.b * e, this.opacity);
	},
	rgb() {
		return this;
	},
	clamp() {
		return new lj(mj(this.r), mj(this.g), mj(this.b), pj(this.opacity));
	},
	displayable() {
		return -.5 <= this.r && this.r < 255.5 && -.5 <= this.g && this.g < 255.5 && -.5 <= this.b && this.b < 255.5 && 0 <= this.opacity && this.opacity <= 1;
	},
	hex: uj,
	formatHex: uj,
	formatHex8: dj,
	formatRgb: fj,
	toString: fj
}));
function uj() {
	return `#${hj(this.r)}${hj(this.g)}${hj(this.b)}`;
}
function dj() {
	return `#${hj(this.r)}${hj(this.g)}${hj(this.b)}${hj((isNaN(this.opacity) ? 1 : this.opacity) * 255)}`;
}
function fj() {
	let e = pj(this.opacity);
	return `${e === 1 ? "rgb(" : "rgba("}${mj(this.r)}, ${mj(this.g)}, ${mj(this.b)}${e === 1 ? ")" : `, ${e})`}`;
}
function pj(e) {
	return isNaN(e) ? 1 : Math.max(0, Math.min(1, e));
}
function mj(e) {
	return Math.max(0, Math.min(255, Math.round(e) || 0));
}
function hj(e) {
	return e = mj(e), (e < 16 ? "0" : "") + e.toString(16);
}
function gj(e, t, n, r) {
	return r <= 0 ? e = t = n = NaN : n <= 0 || n >= 1 ? e = t = NaN : t <= 0 && (e = NaN), new yj(e, t, n, r);
}
function _j(e) {
	if (e instanceof yj) return new yj(e.h, e.s, e.l, e.opacity);
	if (e instanceof BA || (e = ij(e)), !e) return new yj();
	if (e instanceof yj) return e;
	e = e.rgb();
	var t = e.r / 255, n = e.g / 255, r = e.b / 255, i = Math.min(t, n, r), a = Math.max(t, n, r), o = NaN, s = a - i, c = (a + i) / 2;
	return s ? (o = t === a ? (n - r) / s + (n < r) * 6 : n === a ? (r - t) / s + 2 : (t - n) / s + 4, s /= c < .5 ? a + i : 2 - a - i, o *= 60) : s = c > 0 && c < 1 ? 0 : o, new yj(o, s, c, e.opacity);
}
function vj(e, t, n, r) {
	return arguments.length === 1 ? _j(e) : new yj(e, t, n, r ?? 1);
}
function yj(e, t, n, r) {
	this.h = +e, this.s = +t, this.l = +n, this.opacity = +r;
}
RA(yj, vj, zA(BA, {
	brighter(e) {
		return e = e == null ? HA : HA ** +e, new yj(this.h, this.s, this.l * e, this.opacity);
	},
	darker(e) {
		return e = e == null ? VA : VA ** +e, new yj(this.h, this.s, this.l * e, this.opacity);
	},
	rgb() {
		var e = this.h % 360 + (this.h < 0) * 360, t = isNaN(e) || isNaN(this.s) ? 0 : this.s, n = this.l, r = n + (n < .5 ? n : 1 - n) * t, i = 2 * n - r;
		return new lj(Sj(e >= 240 ? e - 240 : e + 120, i, r), Sj(e, i, r), Sj(e < 120 ? e + 240 : e - 120, i, r), this.opacity);
	},
	clamp() {
		return new yj(bj(this.h), xj(this.s), xj(this.l), pj(this.opacity));
	},
	displayable() {
		return (0 <= this.s && this.s <= 1 || isNaN(this.s)) && 0 <= this.l && this.l <= 1 && 0 <= this.opacity && this.opacity <= 1;
	},
	formatHsl() {
		let e = pj(this.opacity);
		return `${e === 1 ? "hsl(" : "hsla("}${bj(this.h)}, ${xj(this.s) * 100}%, ${xj(this.l) * 100}%${e === 1 ? ")" : `, ${e})`}`;
	}
}));
function bj(e) {
	return e = (e || 0) % 360, e < 0 ? e + 360 : e;
}
function xj(e) {
	return Math.max(0, Math.min(1, e || 0));
}
function Sj(e, t, n) {
	return (e < 60 ? t + (n - t) * e / 60 : e < 180 ? n : e < 240 ? t + (n - t) * (240 - e) / 60 : t) * 255;
}
// node_modules/d3-interpolate/src/constant.js
var Cj = (e) => () => e;
// node_modules/d3-interpolate/src/color.js
function wj(e, t) {
	return function(n) {
		return e + n * t;
	};
}
function Tj(e, t, n) {
	return e **= +n, t = t ** +n - e, n = 1 / n, function(r) {
		return (e + r * t) ** +n;
	};
}
function Ej(e) {
	return (e = +e) == 1 ? Dj : function(t, n) {
		return n - t ? Tj(t, n, e) : Cj(isNaN(t) ? n : t);
	};
}
function Dj(e, t) {
	var n = t - e;
	return n ? wj(e, n) : Cj(isNaN(e) ? t : e);
}
// node_modules/d3-interpolate/src/rgb.js
var Oj = (function e(t) {
	var n = Ej(t);
	function r(e, t) {
		var r = n((e = cj(e)).r, (t = cj(t)).r), i = n(e.g, t.g), a = n(e.b, t.b), o = Dj(e.opacity, t.opacity);
		return function(t) {
			return e.r = r(t), e.g = i(t), e.b = a(t), e.opacity = o(t), e + "";
		};
	}
	return r.gamma = e, r;
})(1);
// node_modules/d3-interpolate/src/number.js
function kj(e, t) {
	return e = +e, t = +t, function(n) {
		return e * (1 - n) + t * n;
	};
}
// node_modules/d3-interpolate/src/string.js
var Aj = /[-+]?(?:\d+\.?\d*|\.?\d+)(?:[eE][-+]?\d+)?/g, jj = new RegExp(Aj.source, "g");
function Mj(e) {
	return function() {
		return e;
	};
}
function Nj(e) {
	return function(t) {
		return e(t) + "";
	};
}
function Pj(e, t) {
	var n = Aj.lastIndex = jj.lastIndex = 0, r, i, a, o = -1, s = [], c = [];
	for (e += "", t += ""; (r = Aj.exec(e)) && (i = jj.exec(t));) (a = i.index) > n && (a = t.slice(n, a), s[o] ? s[o] += a : s[++o] = a), (r = r[0]) === (i = i[0]) ? s[o] ? s[o] += i : s[++o] = i : (s[++o] = null, c.push({
		i: o,
		x: kj(r, i)
	})), n = jj.lastIndex;
	return n < t.length && (a = t.slice(n), s[o] ? s[o] += a : s[++o] = a), s.length < 2 ? c[0] ? Nj(c[0].x) : Mj(t) : (t = c.length, function(e) {
		for (var n = 0, r; n < t; ++n) s[(r = c[n]).i] = r.x(e);
		return s.join("");
	});
}
// node_modules/d3-interpolate/src/transform/decompose.js
var Fj = 180 / Math.PI, Ij = {
	translateX: 0,
	translateY: 0,
	rotate: 0,
	skewX: 0,
	scaleX: 1,
	scaleY: 1
};
function Lj(e, t, n, r, i, a) {
	var o, s, c;
	return (o = Math.sqrt(e * e + t * t)) && (e /= o, t /= o), (c = e * n + t * r) && (n -= e * c, r -= t * c), (s = Math.sqrt(n * n + r * r)) && (n /= s, r /= s, c /= s), e * r < t * n && (e = -e, t = -t, c = -c, o = -o), {
		translateX: i,
		translateY: a,
		rotate: Math.atan2(t, e) * Fj,
		skewX: Math.atan(c) * Fj,
		scaleX: o,
		scaleY: s
	};
}
// node_modules/d3-interpolate/src/transform/parse.js
var Rj;
function zj(e) {
	let t = new (typeof DOMMatrix == "function" ? DOMMatrix : WebKitCSSMatrix)(e + "");
	return t.isIdentity ? Ij : Lj(t.a, t.b, t.c, t.d, t.e, t.f);
}
function Bj(e) {
	return e == null || (Rj ||= document.createElementNS("http://www.w3.org/2000/svg", "g"), Rj.setAttribute("transform", e), !(e = Rj.transform.baseVal.consolidate())) ? Ij : (e = e.matrix, Lj(e.a, e.b, e.c, e.d, e.e, e.f));
}
// node_modules/d3-interpolate/src/transform/index.js
function Vj(e, t, n, r) {
	function i(e) {
		return e.length ? e.pop() + " " : "";
	}
	function a(e, r, i, a, o, s) {
		if (e !== i || r !== a) {
			var c = o.push("translate(", null, t, null, n);
			s.push({
				i: c - 4,
				x: kj(e, i)
			}, {
				i: c - 2,
				x: kj(r, a)
			});
		} else (i || a) && o.push("translate(" + i + t + a + n);
	}
	function o(e, t, n, a) {
		e === t ? t && n.push(i(n) + "rotate(" + t + r) : (e - t > 180 ? t += 360 : t - e > 180 && (e += 360), a.push({
			i: n.push(i(n) + "rotate(", null, r) - 2,
			x: kj(e, t)
		}));
	}
	function s(e, t, n, a) {
		e === t ? t && n.push(i(n) + "skewX(" + t + r) : a.push({
			i: n.push(i(n) + "skewX(", null, r) - 2,
			x: kj(e, t)
		});
	}
	function c(e, t, n, r, a, o) {
		if (e !== n || t !== r) {
			var s = a.push(i(a) + "scale(", null, ",", null, ")");
			o.push({
				i: s - 4,
				x: kj(e, n)
			}, {
				i: s - 2,
				x: kj(t, r)
			});
		} else (n !== 1 || r !== 1) && a.push(i(a) + "scale(" + n + "," + r + ")");
	}
	return function(t, n) {
		var r = [], i = [];
		return t = e(t), n = e(n), a(t.translateX, t.translateY, n.translateX, n.translateY, r, i), o(t.rotate, n.rotate, r, i), s(t.skewX, n.skewX, r, i), c(t.scaleX, t.scaleY, n.scaleX, n.scaleY, r, i), t = n = null, function(e) {
			for (var t = -1, n = i.length, a; ++t < n;) r[(a = i[t]).i] = a.x(e);
			return r.join("");
		};
	};
}
var Hj = Vj(zj, "px, ", "px)", "deg)"), Uj = Vj(Bj, ", ", ")", ")"), Wj = 1e-12;
function Gj(e) {
	return ((e = Math.exp(e)) + 1 / e) / 2;
}
function Kj(e) {
	return ((e = Math.exp(e)) - 1 / e) / 2;
}
function qj(e) {
	return ((e = Math.exp(2 * e)) - 1) / (e + 1);
}
var Jj = (function e(t, n, r) {
	function i(e, i) {
		var a = e[0], o = e[1], s = e[2], c = i[0], l = i[1], u = i[2], d = c - a, f = l - o, p = d * d + f * f, m, h;
		if (p < Wj) h = Math.log(u / s) / t, m = function(e) {
			return [
				a + e * d,
				o + e * f,
				s * Math.exp(t * e * h)
			];
		};
		else {
			var g = Math.sqrt(p), _ = (u * u - s * s + r * p) / (2 * s * n * g), v = (u * u - s * s - r * p) / (2 * u * n * g), y = Math.log(Math.sqrt(_ * _ + 1) - _);
			h = (Math.log(Math.sqrt(v * v + 1) - v) - y) / t, m = function(e) {
				var r = e * h, i = Gj(y), c = s / (n * g) * (i * qj(t * r + y) - Kj(y));
				return [
					a + c * d,
					o + c * f,
					s * i / Gj(t * r + y)
				];
			};
		}
		return m.duration = h * 1e3 * t / Math.SQRT2, m;
	}
	return i.rho = function(t) {
		var n = Math.max(.001, +t), r = n * n;
		return e(n, r, r * r);
	}, i;
})(Math.SQRT2, 2, 4), Yj = 0, Xj = 0, Zj = 0, Qj = 1e3, $j, eM, tM = 0, nM = 0, rM = 0, iM = typeof performance == "object" && performance.now ? performance : Date, aM = typeof window == "object" && window.requestAnimationFrame ? window.requestAnimationFrame.bind(window) : function(e) {
	setTimeout(e, 17);
};
function oM() {
	return nM ||= (aM(sM), iM.now() + rM);
}
function sM() {
	nM = 0;
}
function cM() {
	this._call = this._time = this._next = null;
}
cM.prototype = lM.prototype = {
	constructor: cM,
	restart: function(e, t, n) {
		if (typeof e != "function") throw TypeError("callback is not a function");
		n = (n == null ? oM() : +n) + (t == null ? 0 : +t), !this._next && eM !== this && (eM ? eM._next = this : $j = this, eM = this), this._call = e, this._time = n, mM();
	},
	stop: function() {
		this._call && (this._call = null, this._time = Infinity, mM());
	}
};
function lM(e, t, n) {
	var r = new cM();
	return r.restart(e, t, n), r;
}
function uM() {
	oM(), ++Yj;
	for (var e = $j, t; e;) (t = nM - e._time) >= 0 && e._call.call(void 0, t), e = e._next;
	--Yj;
}
function dM() {
	nM = (tM = iM.now()) + rM, Yj = Xj = 0;
	try {
		uM();
	} finally {
		Yj = 0, pM(), nM = 0;
	}
}
function fM() {
	var e = iM.now(), t = e - tM;
	t > Qj && (rM -= t, tM = e);
}
function pM() {
	for (var e, t = $j, n, r = Infinity; t;) t._call ? (r > t._time && (r = t._time), e = t, t = t._next) : (n = t._next, t._next = null, t = e ? e._next = n : $j = n);
	eM = e, mM(r);
}
function mM(e) {
	Yj || (Xj &&= clearTimeout(Xj), e - nM > 24 ? (e < Infinity && (Xj = setTimeout(dM, e - iM.now() - rM)), Zj &&= clearInterval(Zj)) : (Zj ||= (tM = iM.now(), setInterval(fM, Qj)), Yj = 1, aM(dM)));
}
// node_modules/d3-timer/src/timeout.js
function hM(e, t, n) {
	var r = new cM();
	return t = t == null ? 0 : +t, r.restart((n) => {
		r.stop(), e(n + t);
	}, t, n), r;
}
// node_modules/d3-transition/src/transition/schedule.js
var gM = yO("start", "end", "cancel", "interrupt"), _M = [];
function vM(e, t, n, r, i, a) {
	var o = e.__transition;
	if (!o) e.__transition = {};
	else if (n in o) return;
	SM(e, n, {
		name: t,
		index: r,
		group: i,
		on: gM,
		tween: _M,
		time: a.time,
		delay: a.delay,
		duration: a.duration,
		ease: a.ease,
		timer: null,
		state: 0
	});
}
function yM(e, t) {
	var n = xM(e, t);
	if (n.state > 0) throw Error("too late; already scheduled");
	return n;
}
function bM(e, t) {
	var n = xM(e, t);
	if (n.state > 3) throw Error("too late; already running");
	return n;
}
function xM(e, t) {
	var n = e.__transition;
	if (!n || !(n = n[t])) throw Error("transition not found");
	return n;
}
function SM(e, t, n) {
	var r = e.__transition, i;
	r[t] = n, n.timer = lM(a, 0, n.time);
	function a(e) {
		n.state = 1, n.timer.restart(o, n.delay, n.time), n.delay <= e && o(e - n.delay);
	}
	function o(a) {
		var l, u, d, f;
		if (n.state !== 1) return c();
		for (l in r) if (f = r[l], f.name === n.name) {
			if (f.state === 3) return hM(o);
			f.state === 4 ? (f.state = 6, f.timer.stop(), f.on.call("interrupt", e, e.__data__, f.index, f.group), delete r[l]) : +l < t && (f.state = 6, f.timer.stop(), f.on.call("cancel", e, e.__data__, f.index, f.group), delete r[l]);
		}
		if (hM(function() {
			n.state === 3 && (n.state = 4, n.timer.restart(s, n.delay, n.time), s(a));
		}), n.state = 2, n.on.call("start", e, e.__data__, n.index, n.group), n.state === 2) {
			for (n.state = 3, i = Array(d = n.tween.length), l = 0, u = -1; l < d; ++l) (f = n.tween[l].value.call(e, e.__data__, n.index, n.group)) && (i[++u] = f);
			i.length = u + 1;
		}
	}
	function s(t) {
		for (var r = t < n.duration ? n.ease.call(null, t / n.duration) : (n.timer.restart(c), n.state = 5, 1), a = -1, o = i.length; ++a < o;) i[a].call(e, r);
		n.state === 5 && (n.on.call("end", e, e.__data__, n.index, n.group), c());
	}
	function c() {
		for (var i in n.state = 6, n.timer.stop(), delete r[t], r) return;
		delete e.__transition;
	}
}
// node_modules/d3-transition/src/interrupt.js
function CM(e, t) {
	var n = e.__transition, r, i, a = !0, o;
	if (n) {
		for (o in t = t == null ? null : t + "", n) (r = n[o]).name === t ? (i = r.state > 2 && r.state < 5, r.state = 6, r.timer.stop(), r.on.call(i ? "interrupt" : "cancel", e, e.__data__, r.index, r.group), delete n[o]) : a = !1;
		a && delete e.__transition;
	}
}
// node_modules/d3-transition/src/selection/interrupt.js
function wM(e) {
	return this.each(function() {
		CM(this, e);
	});
}
// node_modules/d3-transition/src/transition/tween.js
function TM(e, t) {
	var n, r;
	return function() {
		var i = bM(this, e), a = i.tween;
		if (a !== n) {
			r = n = a;
			for (var o = 0, s = r.length; o < s; ++o) if (r[o].name === t) {
				r = r.slice(), r.splice(o, 1);
				break;
			}
		}
		i.tween = r;
	};
}
function EM(e, t, n) {
	var r, i;
	if (typeof n != "function") throw Error();
	return function() {
		var a = bM(this, e), o = a.tween;
		if (o !== r) {
			i = (r = o).slice();
			for (var s = {
				name: t,
				value: n
			}, c = 0, l = i.length; c < l; ++c) if (i[c].name === t) {
				i[c] = s;
				break;
			}
			c === l && i.push(s);
		}
		a.tween = i;
	};
}
function DM(e, t) {
	var n = this._id;
	if (e += "", arguments.length < 2) {
		for (var r = xM(this.node(), n).tween, i = 0, a = r.length, o; i < a; ++i) if ((o = r[i]).name === e) return o.value;
		return null;
	}
	return this.each((t == null ? TM : EM)(n, e, t));
}
function OM(e, t, n) {
	var r = e._id;
	return e.each(function() {
		var e = bM(this, r);
		(e.value ||= {})[t] = n.apply(this, arguments);
	}), function(e) {
		return xM(e, r).value[t];
	};
}
// node_modules/d3-transition/src/transition/interpolate.js
function kM(e, t) {
	var n;
	return (typeof t == "number" ? kj : t instanceof ij ? Oj : (n = ij(t)) ? (t = n, Oj) : Pj)(e, t);
}
// node_modules/d3-transition/src/transition/attr.js
function AM(e) {
	return function() {
		this.removeAttribute(e);
	};
}
function jM(e) {
	return function() {
		this.removeAttributeNS(e.space, e.local);
	};
}
function MM(e, t, n) {
	var r, i = n + "", a;
	return function() {
		var o = this.getAttribute(e);
		return o === i ? null : o === r ? a : a = t(r = o, n);
	};
}
function NM(e, t, n) {
	var r, i = n + "", a;
	return function() {
		var o = this.getAttributeNS(e.space, e.local);
		return o === i ? null : o === r ? a : a = t(r = o, n);
	};
}
function PM(e, t, n) {
	var r, i, a;
	return function() {
		var o, s = n(this), c;
		return s == null ? void this.removeAttribute(e) : (o = this.getAttribute(e), c = s + "", o === c ? null : o === r && c === i ? a : (i = c, a = t(r = o, s)));
	};
}
function FM(e, t, n) {
	var r, i, a;
	return function() {
		var o, s = n(this), c;
		return s == null ? void this.removeAttributeNS(e.space, e.local) : (o = this.getAttributeNS(e.space, e.local), c = s + "", o === c ? null : o === r && c === i ? a : (i = c, a = t(r = o, s)));
	};
}
function IM(e, t) {
	var n = TO(e), r = n === "transform" ? Uj : kM;
	return this.attrTween(e, typeof t == "function" ? (n.local ? FM : PM)(n, r, OM(this, "attr." + e, t)) : t == null ? (n.local ? jM : AM)(n) : (n.local ? NM : MM)(n, r, t));
}
// node_modules/d3-transition/src/transition/attrTween.js
function LM(e, t) {
	return function(n) {
		this.setAttribute(e, t.call(this, n));
	};
}
function RM(e, t) {
	return function(n) {
		this.setAttributeNS(e.space, e.local, t.call(this, n));
	};
}
function zM(e, t) {
	var n, r;
	function i() {
		var i = t.apply(this, arguments);
		return i !== r && (n = (r = i) && RM(e, i)), n;
	}
	return i._value = t, i;
}
function BM(e, t) {
	var n, r;
	function i() {
		var i = t.apply(this, arguments);
		return i !== r && (n = (r = i) && LM(e, i)), n;
	}
	return i._value = t, i;
}
function VM(e, t) {
	var n = "attr." + e;
	if (arguments.length < 2) return (n = this.tween(n)) && n._value;
	if (t == null) return this.tween(n, null);
	if (typeof t != "function") throw Error();
	var r = TO(e);
	return this.tween(n, (r.local ? zM : BM)(r, t));
}
// node_modules/d3-transition/src/transition/delay.js
function HM(e, t) {
	return function() {
		yM(this, e).delay = +t.apply(this, arguments);
	};
}
function UM(e, t) {
	return t = +t, function() {
		yM(this, e).delay = t;
	};
}
function WM(e) {
	var t = this._id;
	return arguments.length ? this.each((typeof e == "function" ? HM : UM)(t, e)) : xM(this.node(), t).delay;
}
// node_modules/d3-transition/src/transition/duration.js
function GM(e, t) {
	return function() {
		bM(this, e).duration = +t.apply(this, arguments);
	};
}
function KM(e, t) {
	return t = +t, function() {
		bM(this, e).duration = t;
	};
}
function qM(e) {
	var t = this._id;
	return arguments.length ? this.each((typeof e == "function" ? GM : KM)(t, e)) : xM(this.node(), t).duration;
}
// node_modules/d3-transition/src/transition/ease.js
function JM(e, t) {
	if (typeof t != "function") throw Error();
	return function() {
		bM(this, e).ease = t;
	};
}
function YM(e) {
	var t = this._id;
	return arguments.length ? this.each(JM(t, e)) : xM(this.node(), t).ease;
}
// node_modules/d3-transition/src/transition/easeVarying.js
function XM(e, t) {
	return function() {
		var n = t.apply(this, arguments);
		if (typeof n != "function") throw Error();
		bM(this, e).ease = n;
	};
}
function ZM(e) {
	if (typeof e != "function") throw Error();
	return this.each(XM(this._id, e));
}
// node_modules/d3-transition/src/transition/filter.js
function QM(e) {
	typeof e != "function" && (e = LO(e));
	for (var t = this._groups, n = t.length, r = Array(n), i = 0; i < n; ++i) for (var a = t[i], o = a.length, s = r[i] = [], c, l = 0; l < o; ++l) (c = a[l]) && e.call(c, c.__data__, l, a) && s.push(c);
	return new DN(r, this._parents, this._name, this._id);
}
// node_modules/d3-transition/src/transition/merge.js
function $M(e) {
	if (e._id !== this._id) throw Error();
	for (var t = this._groups, n = e._groups, r = t.length, i = n.length, a = Math.min(r, i), o = Array(r), s = 0; s < a; ++s) for (var c = t[s], l = n[s], u = c.length, d = o[s] = Array(u), f, p = 0; p < u; ++p) (f = c[p] || l[p]) && (d[p] = f);
	for (; s < r; ++s) o[s] = t[s];
	return new DN(o, this._parents, this._name, this._id);
}
// node_modules/d3-transition/src/transition/on.js
function eN(e) {
	return (e + "").trim().split(/^|\s+/).every(function(e) {
		var t = e.indexOf(".");
		return t >= 0 && (e = e.slice(0, t)), !e || e === "start";
	});
}
function tN(e, t, n) {
	var r, i, a = eN(t) ? yM : bM;
	return function() {
		var o = a(this, e), s = o.on;
		s !== r && (i = (r = s).copy()).on(t, n), o.on = i;
	};
}
function nN(e, t) {
	var n = this._id;
	return arguments.length < 2 ? xM(this.node(), n).on.on(e) : this.each(tN(n, e, t));
}
// node_modules/d3-transition/src/transition/remove.js
function rN(e) {
	return function() {
		var t = this.parentNode;
		for (var n in this.__transition) if (+n !== e) return;
		t && t.removeChild(this);
	};
}
function iN() {
	return this.on("end.remove", rN(this._id));
}
// node_modules/d3-transition/src/transition/select.js
function aN(e) {
	var t = this._name, n = this._id;
	typeof e != "function" && (e = AO(e));
	for (var r = this._groups, i = r.length, a = Array(i), o = 0; o < i; ++o) for (var s = r[o], c = s.length, l = a[o] = Array(c), u, d, f = 0; f < c; ++f) (u = s[f]) && (d = e.call(u, u.__data__, f, s)) && ("__data__" in u && (d.__data__ = u.__data__), l[f] = d, vM(l[f], t, n, f, l, xM(u, n)));
	return new DN(a, this._parents, t, n);
}
// node_modules/d3-transition/src/transition/selectAll.js
function oN(e) {
	var t = this._name, n = this._id;
	typeof e != "function" && (e = PO(e));
	for (var r = this._groups, i = r.length, a = [], o = [], s = 0; s < i; ++s) for (var c = r[s], l = c.length, u, d = 0; d < l; ++d) if (u = c[d]) {
		for (var f = e.call(u, u.__data__, d, c), p, m = xM(u, n), h = 0, g = f.length; h < g; ++h) (p = f[h]) && vM(p, t, n, h, f, m);
		a.push(f), o.push(u);
	}
	return new DN(a, o, t, n);
}
// node_modules/d3-transition/src/transition/selection.js
var sN = bA.prototype.constructor;
function cN() {
	return new sN(this._groups, this._parents);
}
// node_modules/d3-transition/src/transition/style.js
function lN(e, t) {
	var n, r, i;
	return function() {
		var a = Dk(this, e), o = (this.style.removeProperty(e), Dk(this, e));
		return a === o ? null : a === n && o === r ? i : i = t(n = a, r = o);
	};
}
function uN(e) {
	return function() {
		this.style.removeProperty(e);
	};
}
function dN(e, t, n) {
	var r, i = n + "", a;
	return function() {
		var o = Dk(this, e);
		return o === i ? null : o === r ? a : a = t(r = o, n);
	};
}
function fN(e, t, n) {
	var r, i, a;
	return function() {
		var o = Dk(this, e), s = n(this), c = s + "";
		return s ?? (c = s = (this.style.removeProperty(e), Dk(this, e))), o === c ? null : o === r && c === i ? a : (i = c, a = t(r = o, s));
	};
}
function pN(e, t) {
	var n, r, i, a = "style." + t, o = "end." + a, s;
	return function() {
		var c = bM(this, e), l = c.on, u = c.value[a] == null ? s ||= uN(t) : void 0;
		(l !== n || i !== u) && (r = (n = l).copy()).on(o, i = u), c.on = r;
	};
}
function mN(e, t, n) {
	var r = (e += "") == "transform" ? Hj : kM;
	return t == null ? this.styleTween(e, lN(e, r)).on("end.style." + e, uN(e)) : typeof t == "function" ? this.styleTween(e, fN(e, r, OM(this, "style." + e, t))).each(pN(this._id, e)) : this.styleTween(e, dN(e, r, t), n).on("end.style." + e, null);
}
// node_modules/d3-transition/src/transition/styleTween.js
function hN(e, t, n) {
	return function(r) {
		this.style.setProperty(e, t.call(this, r), n);
	};
}
function gN(e, t, n) {
	var r, i;
	function a() {
		var a = t.apply(this, arguments);
		return a !== i && (r = (i = a) && hN(e, a, n)), r;
	}
	return a._value = t, a;
}
function _N(e, t, n) {
	var r = "style." + (e += "");
	if (arguments.length < 2) return (r = this.tween(r)) && r._value;
	if (t == null) return this.tween(r, null);
	if (typeof t != "function") throw Error();
	return this.tween(r, gN(e, t, n ?? ""));
}
// node_modules/d3-transition/src/transition/text.js
function vN(e) {
	return function() {
		this.textContent = e;
	};
}
function yN(e) {
	return function() {
		var t = e(this);
		this.textContent = t ?? "";
	};
}
function bN(e) {
	return this.tween("text", typeof e == "function" ? yN(OM(this, "text", e)) : vN(e == null ? "" : e + ""));
}
// node_modules/d3-transition/src/transition/textTween.js
function xN(e) {
	return function(t) {
		this.textContent = e.call(this, t);
	};
}
function SN(e) {
	var t, n;
	function r() {
		var r = e.apply(this, arguments);
		return r !== n && (t = (n = r) && xN(r)), t;
	}
	return r._value = e, r;
}
function CN(e) {
	var t = "text";
	if (arguments.length < 1) return (t = this.tween(t)) && t._value;
	if (e == null) return this.tween(t, null);
	if (typeof e != "function") throw Error();
	return this.tween(t, SN(e));
}
// node_modules/d3-transition/src/transition/transition.js
function wN() {
	for (var e = this._name, t = this._id, n = ON(), r = this._groups, i = r.length, a = 0; a < i; ++a) for (var o = r[a], s = o.length, c, l = 0; l < s; ++l) if (c = o[l]) {
		var u = xM(c, t);
		vM(c, e, n, l, o, {
			time: u.time + u.delay + u.duration,
			delay: 0,
			duration: u.duration,
			ease: u.ease
		});
	}
	return new DN(r, this._parents, e, n);
}
// node_modules/d3-transition/src/transition/end.js
function TN() {
	var e, t, n = this, r = n._id, i = n.size();
	return new Promise(function(a, o) {
		var s = { value: o }, c = { value: function() {
			--i === 0 && a();
		} };
		n.each(function() {
			var n = bM(this, r), i = n.on;
			i !== e && (t = (e = i).copy(), t._.cancel.push(s), t._.interrupt.push(s), t._.end.push(c)), n.on = t;
		}), i === 0 && a();
	});
}
// node_modules/d3-transition/src/transition/index.js
var EN = 0;
function DN(e, t, n, r) {
	this._groups = e, this._parents = t, this._name = n, this._id = r;
}
function ON() {
	return ++EN;
}
var kN = bA.prototype;
DN.prototype = {
	constructor: DN,
	select: aN,
	selectAll: oN,
	selectChild: kN.selectChild,
	selectChildren: kN.selectChildren,
	filter: QM,
	merge: $M,
	selection: cN,
	transition: wN,
	call: kN.call,
	nodes: kN.nodes,
	node: kN.node,
	size: kN.size,
	empty: kN.empty,
	each: kN.each,
	on: nN,
	attr: IM,
	attrTween: VM,
	style: mN,
	styleTween: _N,
	text: bN,
	textTween: CN,
	remove: iN,
	tween: DM,
	delay: WM,
	duration: qM,
	ease: YM,
	easeVarying: ZM,
	end: TN,
	[Symbol.iterator]: kN[Symbol.iterator]
};
// node_modules/d3-ease/src/cubic.js
function AN(e) {
	return ((e *= 2) <= 1 ? e * e * e : (e -= 2) * e * e + 2) / 2;
}
// node_modules/d3-transition/src/selection/transition.js
var jN = {
	time: null,
	delay: 0,
	duration: 250,
	ease: AN
};
function MN(e, t) {
	for (var n; !(n = e.__transition) || !(n = n[t]);) if (!(e = e.parentNode)) throw Error(`transition ${t} not found`);
	return n;
}
function NN(e) {
	var t, n;
	e instanceof DN ? (t = e._id, e = e._name) : (t = ON(), (n = jN).time = oM(), e = e == null ? null : e + "");
	for (var r = this._groups, i = r.length, a = 0; a < i; ++a) for (var o = r[a], s = o.length, c, l = 0; l < s; ++l) (c = o[l]) && vM(c, e, t, l, o, n || MN(c, t));
	return new DN(r, this._parents, e, t);
}
bA.prototype.interrupt = wM, bA.prototype.transition = NN;
// node_modules/d3-brush/src/brush.js
var { abs: PN, max: FN, min: IN } = Math;
["w", "e"].map(LN), ["n", "s"].map(LN), [
	"n",
	"w",
	"e",
	"s",
	"nw",
	"ne",
	"sw",
	"se"
].map(LN);
function LN(e) {
	return { type: e };
}
// node_modules/d3-quadtree/src/add.js
function RN(e) {
	let t = +this._x.call(null, e), n = +this._y.call(null, e);
	return zN(this.cover(t, n), t, n, e);
}
function zN(e, t, n, r) {
	if (isNaN(t) || isNaN(n)) return e;
	var i, a = e._root, o = { data: r }, s = e._x0, c = e._y0, l = e._x1, u = e._y1, d, f, p, m, h, g, _, v;
	if (!a) return e._root = o, e;
	for (; a.length;) if ((h = t >= (d = (s + l) / 2)) ? s = d : l = d, (g = n >= (f = (c + u) / 2)) ? c = f : u = f, i = a, !(a = a[_ = g << 1 | h])) return i[_] = o, e;
	if (p = +e._x.call(null, a.data), m = +e._y.call(null, a.data), t === p && n === m) return o.next = a, i ? i[_] = o : e._root = o, e;
	do
		i = i ? i[_] = [
			,
			,
			,
			,
		] : e._root = [
			,
			,
			,
			,
		], (h = t >= (d = (s + l) / 2)) ? s = d : l = d, (g = n >= (f = (c + u) / 2)) ? c = f : u = f;
	while ((_ = g << 1 | h) == (v = (m >= f) << 1 | p >= d));
	return i[v] = a, i[_] = o, e;
}
function BN(e) {
	var t, n, r = e.length, i, a, o = Array(r), s = Array(r), c = Infinity, l = Infinity, u = -Infinity, d = -Infinity;
	for (n = 0; n < r; ++n) isNaN(i = +this._x.call(null, t = e[n])) || isNaN(a = +this._y.call(null, t)) || (o[n] = i, s[n] = a, i < c && (c = i), i > u && (u = i), a < l && (l = a), a > d && (d = a));
	if (c > u || l > d) return this;
	for (this.cover(c, l).cover(u, d), n = 0; n < r; ++n) zN(this, o[n], s[n], e[n]);
	return this;
}
// node_modules/d3-quadtree/src/cover.js
function VN(e, t) {
	if (isNaN(e = +e) || isNaN(t = +t)) return this;
	var n = this._x0, r = this._y0, i = this._x1, a = this._y1;
	if (isNaN(n)) i = (n = Math.floor(e)) + 1, a = (r = Math.floor(t)) + 1;
	else {
		for (var o = i - n || 1, s = this._root, c, l; n > e || e >= i || r > t || t >= a;) switch (l = (t < r) << 1 | e < n, c = [
			,
			,
			,
			,
		], c[l] = s, s = c, o *= 2, l) {
			case 0:
				i = n + o, a = r + o;
				break;
			case 1:
				n = i - o, a = r + o;
				break;
			case 2:
				i = n + o, r = a - o;
				break;
			case 3: n = i - o, r = a - o;
		}
		this._root && this._root.length && (this._root = s);
	}
	return this._x0 = n, this._y0 = r, this._x1 = i, this._y1 = a, this;
}
// node_modules/d3-quadtree/src/data.js
function HN() {
	var e = [];
	return this.visit(function(t) {
		if (!t.length) do
			e.push(t.data);
		while (t = t.next);
	}), e;
}
// node_modules/d3-quadtree/src/extent.js
function UN(e) {
	return arguments.length ? this.cover(+e[0][0], +e[0][1]).cover(+e[1][0], +e[1][1]) : isNaN(this._x0) ? void 0 : [[this._x0, this._y0], [this._x1, this._y1]];
}
// node_modules/d3-quadtree/src/quad.js
function WN(e, t, n, r, i) {
	this.node = e, this.x0 = t, this.y0 = n, this.x1 = r, this.y1 = i;
}
// node_modules/d3-quadtree/src/find.js
function GN(e, t, n) {
	var r, i = this._x0, a = this._y0, o, s, c, l, u = this._x1, d = this._y1, f = [], p = this._root, m, h;
	for (p && f.push(new WN(p, i, a, u, d)), n == null ? n = Infinity : (i = e - n, a = t - n, u = e + n, d = t + n, n *= n); m = f.pop();) if (!(!(p = m.node) || (o = m.x0) > u || (s = m.y0) > d || (c = m.x1) < i || (l = m.y1) < a)) {
		if (p.length) {
			var g = (o + c) / 2, _ = (s + l) / 2;
			f.push(new WN(p[3], g, _, c, l), new WN(p[2], o, _, g, l), new WN(p[1], g, s, c, _), new WN(p[0], o, s, g, _)), (h = (t >= _) << 1 | e >= g) && (m = f[f.length - 1], f[f.length - 1] = f[f.length - 1 - h], f[f.length - 1 - h] = m);
		} else {
			var v = e - +this._x.call(null, p.data), y = t - +this._y.call(null, p.data), b = v * v + y * y;
			if (b < n) {
				var x = Math.sqrt(n = b);
				i = e - x, a = t - x, u = e + x, d = t + x, r = p.data;
			}
		}
	}
	return r;
}
// node_modules/d3-quadtree/src/remove.js
function KN(e) {
	if (isNaN(u = +this._x.call(null, e)) || isNaN(d = +this._y.call(null, e))) return this;
	var t, n = this._root, r, i, a, o = this._x0, s = this._y0, c = this._x1, l = this._y1, u, d, f, p, m, h, g, _;
	if (!n) return this;
	if (n.length) for (;;) {
		if ((m = u >= (f = (o + c) / 2)) ? o = f : c = f, (h = d >= (p = (s + l) / 2)) ? s = p : l = p, t = n, !(n = n[g = h << 1 | m])) return this;
		if (!n.length) break;
		(t[g + 1 & 3] || t[g + 2 & 3] || t[g + 3 & 3]) && (r = t, _ = g);
	}
	for (; n.data !== e;) if (i = n, !(n = n.next)) return this;
	return (a = n.next) && delete n.next, i ? (a ? i.next = a : delete i.next, this) : t ? (a ? t[g] = a : delete t[g], (n = t[0] || t[1] || t[2] || t[3]) && n === (t[3] || t[2] || t[1] || t[0]) && !n.length && (r ? r[_] = n : this._root = n), this) : (this._root = a, this);
}
function qN(e) {
	for (var t = 0, n = e.length; t < n; ++t) this.remove(e[t]);
	return this;
}
// node_modules/d3-quadtree/src/root.js
function JN() {
	return this._root;
}
// node_modules/d3-quadtree/src/size.js
function YN() {
	var e = 0;
	return this.visit(function(t) {
		if (!t.length) do
			++e;
		while (t = t.next);
	}), e;
}
// node_modules/d3-quadtree/src/visit.js
function XN(e) {
	var t = [], n, r = this._root, i, a, o, s, c;
	for (r && t.push(new WN(r, this._x0, this._y0, this._x1, this._y1)); n = t.pop();) if (!e(r = n.node, a = n.x0, o = n.y0, s = n.x1, c = n.y1) && r.length) {
		var l = (a + s) / 2, u = (o + c) / 2;
		(i = r[3]) && t.push(new WN(i, l, u, s, c)), (i = r[2]) && t.push(new WN(i, a, u, l, c)), (i = r[1]) && t.push(new WN(i, l, o, s, u)), (i = r[0]) && t.push(new WN(i, a, o, l, u));
	}
	return this;
}
// node_modules/d3-quadtree/src/visitAfter.js
function ZN(e) {
	var t = [], n = [], r;
	for (this._root && t.push(new WN(this._root, this._x0, this._y0, this._x1, this._y1)); r = t.pop();) {
		var i = r.node;
		if (i.length) {
			var a, o = r.x0, s = r.y0, c = r.x1, l = r.y1, u = (o + c) / 2, d = (s + l) / 2;
			(a = i[0]) && t.push(new WN(a, o, s, u, d)), (a = i[1]) && t.push(new WN(a, u, s, c, d)), (a = i[2]) && t.push(new WN(a, o, d, u, l)), (a = i[3]) && t.push(new WN(a, u, d, c, l));
		}
		n.push(r);
	}
	for (; r = n.pop();) e(r.node, r.x0, r.y0, r.x1, r.y1);
	return this;
}
// node_modules/d3-quadtree/src/x.js
function QN(e) {
	return e[0];
}
function $N(e) {
	return arguments.length ? (this._x = e, this) : this._x;
}
// node_modules/d3-quadtree/src/y.js
function eP(e) {
	return e[1];
}
function tP(e) {
	return arguments.length ? (this._y = e, this) : this._y;
}
// node_modules/d3-quadtree/src/quadtree.js
function nP(e, t, n) {
	var r = new rP(t ?? QN, n ?? eP, NaN, NaN, NaN, NaN);
	return e == null ? r : r.addAll(e);
}
function rP(e, t, n, r, i, a) {
	this._x = e, this._y = t, this._x0 = n, this._y0 = r, this._x1 = i, this._y1 = a, this._root = void 0;
}
function iP(e) {
	for (var t = { data: e.data }, n = t; e = e.next;) n = n.next = { data: e.data };
	return t;
}
var aP = nP.prototype = rP.prototype;
aP.copy = function() {
	var e = new rP(this._x, this._y, this._x0, this._y0, this._x1, this._y1), t = this._root, n, r;
	if (!t) return e;
	if (!t.length) return e._root = iP(t), e;
	for (n = [{
		source: t,
		target: e._root = [
			,
			,
			,
			,
		]
	}]; t = n.pop();) for (var i = 0; i < 4; ++i) (r = t.source[i]) && (r.length ? n.push({
		source: r,
		target: t.target[i] = [
			,
			,
			,
			,
		]
	}) : t.target[i] = iP(r));
	return e;
}, aP.add = RN, aP.addAll = BN, aP.cover = VN, aP.data = HN, aP.extent = UN, aP.find = GN, aP.remove = KN, aP.removeAll = qN, aP.root = JN, aP.size = YN, aP.visit = XN, aP.visitAfter = ZN, aP.x = $N, aP.y = tP;
// node_modules/d3-force/src/constant.js
function oP(e) {
	return function() {
		return e;
	};
}
// node_modules/d3-force/src/jiggle.js
function sP(e) {
	return (e() - .5) * 1e-6;
}
// node_modules/d3-force/src/collide.js
function cP(e) {
	return e.x + e.vx;
}
function lP(e) {
	return e.y + e.vy;
}
function uP(e) {
	var t, n, r, i = 1, a = 1;
	typeof e != "function" && (e = oP(e == null ? 1 : +e));
	function o() {
		for (var e, o = t.length, c, l, u, d, f, p, m = 0; m < a; ++m) for (c = nP(t, cP, lP).visitAfter(s), e = 0; e < o; ++e) l = t[e], f = n[l.index], p = f * f, u = l.x + l.vx, d = l.y + l.vy, c.visit(h);
		function h(e, t, n, a, o) {
			var s = e.data, c = e.r, m = f + c;
			if (s) {
				if (s.index > l.index) {
					var h = u - s.x - s.vx, g = d - s.y - s.vy, _ = h * h + g * g;
					_ < m * m && (h === 0 && (h = sP(r), _ += h * h), g === 0 && (g = sP(r), _ += g * g), _ = (m - (_ = Math.sqrt(_))) / _ * i, l.vx += (h *= _) * (m = (c *= c) / (p + c)), l.vy += (g *= _) * m, s.vx -= h * (m = 1 - m), s.vy -= g * m);
				}
			} else return t > u + m || a < u - m || n > d + m || o < d - m;
		}
	}
	function s(e) {
		if (e.data) return e.r = n[e.data.index];
		for (var t = e.r = 0; t < 4; ++t) e[t] && e[t].r > e.r && (e.r = e[t].r);
	}
	function c() {
		if (t) {
			var r, i = t.length, a;
			for (n = Array(i), r = 0; r < i; ++r) a = t[r], n[a.index] = +e(a, r, t);
		}
	}
	return o.initialize = function(e, n) {
		t = e, r = n, c();
	}, o.iterations = function(e) {
		return arguments.length ? (a = +e, o) : a;
	}, o.strength = function(e) {
		return arguments.length ? (i = +e, o) : i;
	}, o.radius = function(t) {
		return arguments.length ? (e = typeof t == "function" ? t : oP(+t), c(), o) : e;
	}, o;
}
// node_modules/d3-force/src/lcg.js
var dP = 1664525, fP = 1013904223, pP = 4294967296;
function mP() {
	let e = 1;
	return () => (e = (dP * e + fP) % pP) / pP;
}
// node_modules/d3-force/src/simulation.js
var hP = 10, gP = Math.PI * (3 - Math.sqrt(5));
function _P(e) {
	var t, n = 1, r = .001, i = 1 - r ** (1 / 300), a = 0, o = .6, s = /* @__PURE__ */ new Map(), c = lM(d), l = yO("tick", "end"), u = mP();
	e ??= [];
	function d() {
		f(), l.call("tick", t), n < r && (c.stop(), l.call("end", t));
	}
	function f(r) {
		var c, l = e.length, u;
		r === void 0 && (r = 1);
		for (var d = 0; d < r; ++d) for (n += (a - n) * i, s.forEach(function(e) {
			e(n);
		}), c = 0; c < l; ++c) u = e[c], u.fx == null ? u.x += u.vx *= o : (u.x = u.fx, u.vx = 0), u.fy == null ? u.y += u.vy *= o : (u.y = u.fy, u.vy = 0);
		return t;
	}
	function p() {
		for (var t = 0, n = e.length, r; t < n; ++t) {
			if (r = e[t], r.index = t, r.fx != null && (r.x = r.fx), r.fy != null && (r.y = r.fy), isNaN(r.x) || isNaN(r.y)) {
				var i = hP * Math.sqrt(.5 + t), a = t * gP;
				r.x = i * Math.cos(a), r.y = i * Math.sin(a);
			}
			(isNaN(r.vx) || isNaN(r.vy)) && (r.vx = r.vy = 0);
		}
	}
	function m(t) {
		return t.initialize && t.initialize(e, u), t;
	}
	return p(), t = {
		tick: f,
		restart: function() {
			return c.restart(d), t;
		},
		stop: function() {
			return c.stop(), t;
		},
		nodes: function(n) {
			return arguments.length ? (e = n, p(), s.forEach(m), t) : e;
		},
		alpha: function(e) {
			return arguments.length ? (n = +e, t) : n;
		},
		alphaMin: function(e) {
			return arguments.length ? (r = +e, t) : r;
		},
		alphaDecay: function(e) {
			return arguments.length ? (i = +e, t) : +i;
		},
		alphaTarget: function(e) {
			return arguments.length ? (a = +e, t) : a;
		},
		velocityDecay: function(e) {
			return arguments.length ? (o = 1 - e, t) : 1 - o;
		},
		randomSource: function(e) {
			return arguments.length ? (u = e, s.forEach(m), t) : u;
		},
		force: function(e, n) {
			return arguments.length > 1 ? (n == null ? s.delete(e) : s.set(e, m(n)), t) : s.get(e);
		},
		find: function(t, n, r) {
			var i = 0, a = e.length, o, s, c, l, u;
			for (r == null ? r = Infinity : r *= r, i = 0; i < a; ++i) l = e[i], o = t - l.x, s = n - l.y, c = o * o + s * s, c < r && (u = l, r = c);
			return u;
		},
		on: function(e, n) {
			return arguments.length > 1 ? (l.on(e, n), t) : l.on(e);
		}
	};
}
// node_modules/d3-force/src/x.js
function vP(e) {
	var t = oP(.1), n, r, i;
	typeof e != "function" && (e = oP(e == null ? 0 : +e));
	function a(e) {
		for (var t = 0, a = n.length, o; t < a; ++t) o = n[t], o.vx += (i[t] - o.x) * r[t] * e;
	}
	function o() {
		if (n) {
			var a, o = n.length;
			for (r = Array(o), i = Array(o), a = 0; a < o; ++a) r[a] = isNaN(i[a] = +e(n[a], a, n)) ? 0 : +t(n[a], a, n);
		}
	}
	return a.initialize = function(e) {
		n = e, o();
	}, a.strength = function(e) {
		return arguments.length ? (t = typeof e == "function" ? e : oP(+e), o(), a) : t;
	}, a.x = function(t) {
		return arguments.length ? (e = typeof t == "function" ? t : oP(+t), o(), a) : e;
	}, a;
}
// node_modules/d3-force/src/y.js
function yP(e) {
	var t = oP(.1), n, r, i;
	typeof e != "function" && (e = oP(e == null ? 0 : +e));
	function a(e) {
		for (var t = 0, a = n.length, o; t < a; ++t) o = n[t], o.vy += (i[t] - o.y) * r[t] * e;
	}
	function o() {
		if (n) {
			var a, o = n.length;
			for (r = Array(o), i = Array(o), a = 0; a < o; ++a) r[a] = isNaN(i[a] = +e(n[a], a, n)) ? 0 : +t(n[a], a, n);
		}
	}
	return a.initialize = function(e) {
		n = e, o();
	}, a.strength = function(e) {
		return arguments.length ? (t = typeof e == "function" ? e : oP(+e), o(), a) : t;
	}, a.y = function(t) {
		return arguments.length ? (e = typeof t == "function" ? t : oP(+t), o(), a) : e;
	}, a;
}
// node_modules/d3-zoom/src/constant.js
var bP = (e) => () => e;
// node_modules/d3-zoom/src/event.js
function xP(e, { sourceEvent: t, target: n, transform: r, dispatch: i }) {
	Object.defineProperties(this, {
		type: {
			value: e,
			enumerable: !0,
			configurable: !0
		},
		sourceEvent: {
			value: t,
			enumerable: !0,
			configurable: !0
		},
		target: {
			value: n,
			enumerable: !0,
			configurable: !0
		},
		transform: {
			value: r,
			enumerable: !0,
			configurable: !0
		},
		_: { value: i }
	});
}
// node_modules/d3-zoom/src/transform.js
function SP(e, t, n) {
	this.k = e, this.x = t, this.y = n;
}
SP.prototype = {
	constructor: SP,
	scale: function(e) {
		return e === 1 ? this : new SP(this.k * e, this.x, this.y);
	},
	translate: function(e, t) {
		return e === 0 & t === 0 ? this : new SP(this.k, this.x + this.k * e, this.y + this.k * t);
	},
	apply: function(e) {
		return [e[0] * this.k + this.x, e[1] * this.k + this.y];
	},
	applyX: function(e) {
		return e * this.k + this.x;
	},
	applyY: function(e) {
		return e * this.k + this.y;
	},
	invert: function(e) {
		return [(e[0] - this.x) / this.k, (e[1] - this.y) / this.k];
	},
	invertX: function(e) {
		return (e - this.x) / this.k;
	},
	invertY: function(e) {
		return (e - this.y) / this.k;
	},
	rescaleX: function(e) {
		return e.copy().domain(e.range().map(this.invertX, this).map(e.invert, e));
	},
	rescaleY: function(e) {
		return e.copy().domain(e.range().map(this.invertY, this).map(e.invert, e));
	},
	toString: function() {
		return "translate(" + this.x + "," + this.y + ") scale(" + this.k + ")";
	}
};
var CP = new SP(1, 0, 0);
wP.prototype = SP.prototype;
function wP(e) {
	for (; !e.__zoom;) if (!(e = e.parentNode)) return CP;
	return e.__zoom;
}
// node_modules/d3-zoom/src/noevent.js
function TP(e) {
	e.stopImmediatePropagation();
}
function EP(e) {
	e.preventDefault(), e.stopImmediatePropagation();
}
// node_modules/d3-zoom/src/zoom.js
function DP(e) {
	return (!e.ctrlKey || e.type === "wheel") && !e.button;
}
function OP() {
	var e = this;
	return e instanceof SVGElement ? (e = e.ownerSVGElement || e, e.hasAttribute("viewBox") ? (e = e.viewBox.baseVal, [[e.x, e.y], [e.x + e.width, e.y + e.height]]) : [[0, 0], [e.width.baseVal.value, e.height.baseVal.value]]) : [[0, 0], [e.clientWidth, e.clientHeight]];
}
function kP() {
	return this.__zoom || CP;
}
function AP(e) {
	return -e.deltaY * (e.deltaMode === 1 ? .05 : e.deltaMode ? 1 : .002) * (e.ctrlKey ? 10 : 1);
}
function jP() {
	return navigator.maxTouchPoints || "ontouchstart" in this;
}
function MP(e, t, n) {
	var r = e.invertX(t[0][0]) - n[0][0], i = e.invertX(t[1][0]) - n[1][0], a = e.invertY(t[0][1]) - n[0][1], o = e.invertY(t[1][1]) - n[1][1];
	return e.translate(i > r ? (r + i) / 2 : Math.min(0, r) || Math.max(0, i), o > a ? (a + o) / 2 : Math.min(0, a) || Math.max(0, o));
}
function NP() {
	var e = DP, t = OP, n = MP, r = AP, i = jP, a = [0, Infinity], o = [[-Infinity, -Infinity], [Infinity, Infinity]], s = 250, c = Jj, l = yO("start", "zoom", "end"), u, d, f, p = 500, m = 150, h = 0, g = 10;
	function _(e) {
		e.property("__zoom", kP).on("wheel.zoom", w, { passive: !1 }).on("mousedown.zoom", T).on("dblclick.zoom", E).filter(i).on("touchstart.zoom", D).on("touchmove.zoom", ee).on("touchend.zoom touchcancel.zoom", te).style("-webkit-tap-highlight-color", "rgba(0,0,0,0)");
	}
	_.transform = function(e, t, n, r) {
		var i = e.selection ? e.selection() : e;
		i.property("__zoom", kP), e === i ? i.interrupt().each(function() {
			S(this, arguments).event(r).start().zoom(null, typeof t == "function" ? t.apply(this, arguments) : t).end();
		}) : x(e, t, n, r);
	}, _.scaleBy = function(e, t, n, r) {
		_.scaleTo(e, function() {
			return this.__zoom.k * (typeof t == "function" ? t.apply(this, arguments) : t);
		}, n, r);
	}, _.scaleTo = function(e, r, i, a) {
		_.transform(e, function() {
			var e = t.apply(this, arguments), a = this.__zoom, s = i == null ? b(e) : typeof i == "function" ? i.apply(this, arguments) : i, c = a.invert(s), l = typeof r == "function" ? r.apply(this, arguments) : r;
			return n(y(v(a, l), s, c), e, o);
		}, i, a);
	}, _.translateBy = function(e, r, i, a) {
		_.transform(e, function() {
			return n(this.__zoom.translate(typeof r == "function" ? r.apply(this, arguments) : r, typeof i == "function" ? i.apply(this, arguments) : i), t.apply(this, arguments), o);
		}, null, a);
	}, _.translateTo = function(e, r, i, a, s) {
		_.transform(e, function() {
			var e = t.apply(this, arguments), s = this.__zoom, c = a == null ? b(e) : typeof a == "function" ? a.apply(this, arguments) : a;
			return n(CP.translate(c[0], c[1]).scale(s.k).translate(typeof r == "function" ? -r.apply(this, arguments) : -r, typeof i == "function" ? -i.apply(this, arguments) : -i), e, o);
		}, a, s);
	};
	function v(e, t) {
		return t = Math.max(a[0], Math.min(a[1], t)), t === e.k ? e : new SP(t, e.x, e.y);
	}
	function y(e, t, n) {
		var r = t[0] - n[0] * e.k, i = t[1] - n[1] * e.k;
		return r === e.x && i === e.y ? e : new SP(e.k, r, i);
	}
	function b(e) {
		return [(+e[0][0] + +e[1][0]) / 2, (+e[0][1] + +e[1][1]) / 2];
	}
	function x(e, n, r, i) {
		e.on("start.zoom", function() {
			S(this, arguments).event(i).start();
		}).on("interrupt.zoom end.zoom", function() {
			S(this, arguments).event(i).end();
		}).tween("zoom", function() {
			var e = this, a = arguments, o = S(e, a).event(i), s = t.apply(e, a), l = r == null ? b(s) : typeof r == "function" ? r.apply(e, a) : r, u = Math.max(s[1][0] - s[0][0], s[1][1] - s[0][1]), d = e.__zoom, f = typeof n == "function" ? n.apply(e, a) : n, p = c(d.invert(l).concat(u / d.k), f.invert(l).concat(u / f.k));
			return function(e) {
				if (e === 1) e = f;
				else {
					var t = p(e), n = u / t[2];
					e = new SP(n, l[0] - t[0] * n, l[1] - t[1] * n);
				}
				o.zoom(null, e);
			};
		});
	}
	function S(e, t, n) {
		return !n && e.__zooming || new C(e, t);
	}
	function C(e, n) {
		this.that = e, this.args = n, this.active = 0, this.sourceEvent = null, this.extent = t.apply(e, n), this.taps = 0;
	}
	C.prototype = {
		event: function(e) {
			return e && (this.sourceEvent = e), this;
		},
		start: function() {
			return ++this.active === 1 && (this.that.__zooming = this, this.emit("start")), this;
		},
		zoom: function(e, t) {
			return this.mouse && e !== "mouse" && (this.mouse[1] = t.invert(this.mouse[0])), this.touch0 && e !== "touch" && (this.touch0[1] = t.invert(this.touch0[0])), this.touch1 && e !== "touch" && (this.touch1[1] = t.invert(this.touch1[0])), this.that.__zoom = t, this.emit("zoom"), this;
		},
		end: function() {
			return --this.active === 0 && (delete this.that.__zooming, this.emit("end")), this;
		},
		emit: function(e) {
			var t = SA(this.that).datum();
			l.call(e, this.that, new xP(e, {
				sourceEvent: this.sourceEvent,
				target: _,
				type: e,
				transform: this.that.__zoom,
				dispatch: l
			}), t);
		}
	};
	function w(t, ...i) {
		if (!e.apply(this, arguments)) return;
		var s = S(this, i).event(t), c = this.__zoom, l = Math.max(a[0], Math.min(a[1], c.k * 2 ** r.apply(this, arguments))), u = wA(t);
		if (s.wheel) (s.mouse[0][0] !== u[0] || s.mouse[0][1] !== u[1]) && (s.mouse[1] = c.invert(s.mouse[0] = u)), clearTimeout(s.wheel);
		else if (c.k === l) return;
		else s.mouse = [u, c.invert(u)], CM(this), s.start();
		EP(t), s.wheel = setTimeout(d, m), s.zoom("mouse", n(y(v(c, l), s.mouse[0], s.mouse[1]), s.extent, o));
		function d() {
			s.wheel = null, s.end();
		}
	}
	function T(t, ...r) {
		if (f || !e.apply(this, arguments)) return;
		var i = t.currentTarget, a = S(this, r, !0).event(t), s = SA(t.view).on("mousemove.zoom", d, !0).on("mouseup.zoom", p, !0), c = wA(t, i), l = t.clientX, u = t.clientY;
		kA(t.view), TP(t), a.mouse = [c, this.__zoom.invert(c)], CM(this), a.start();
		function d(e) {
			if (EP(e), !a.moved) {
				var t = e.clientX - l, r = e.clientY - u;
				a.moved = t * t + r * r > h;
			}
			a.event(e).zoom("mouse", n(y(a.that.__zoom, a.mouse[0] = wA(e, i), a.mouse[1]), a.extent, o));
		}
		function p(e) {
			s.on("mousemove.zoom mouseup.zoom", null), AA(e.view, a.moved), EP(e), a.event(e).end();
		}
	}
	function E(r, ...i) {
		if (e.apply(this, arguments)) {
			var a = this.__zoom, c = wA(r.changedTouches ? r.changedTouches[0] : r, this), l = a.invert(c), u = a.k * (r.shiftKey ? .5 : 2), d = n(y(v(a, u), c, l), t.apply(this, i), o);
			EP(r), s > 0 ? SA(this).transition().duration(s).call(x, d, c, r) : SA(this).call(_.transform, d, c, r);
		}
	}
	function D(t, ...n) {
		if (e.apply(this, arguments)) {
			var r = t.touches, i = r.length, a = S(this, n, t.changedTouches.length === i).event(t), o, s, c, l;
			for (TP(t), s = 0; s < i; ++s) c = r[s], l = wA(c, this), l = [
				l,
				this.__zoom.invert(l),
				c.identifier
			], a.touch0 ? !a.touch1 && a.touch0[2] !== l[2] && (a.touch1 = l, a.taps = 0) : (a.touch0 = l, o = !0, a.taps = 1 + !!u);
			u &&= clearTimeout(u), o && (a.taps < 2 && (d = l[0], u = setTimeout(function() {
				u = null;
			}, p)), CM(this), a.start());
		}
	}
	function ee(e, ...t) {
		if (this.__zooming) {
			var r = S(this, t).event(e), i = e.changedTouches, a = i.length, s, c, l, u;
			for (EP(e), s = 0; s < a; ++s) c = i[s], l = wA(c, this), r.touch0 && r.touch0[2] === c.identifier ? r.touch0[0] = l : r.touch1 && r.touch1[2] === c.identifier && (r.touch1[0] = l);
			if (c = r.that.__zoom, r.touch1) {
				var d = r.touch0[0], f = r.touch0[1], p = r.touch1[0], m = r.touch1[1], h = (h = p[0] - d[0]) * h + (h = p[1] - d[1]) * h, g = (g = m[0] - f[0]) * g + (g = m[1] - f[1]) * g;
				c = v(c, Math.sqrt(h / g)), l = [(d[0] + p[0]) / 2, (d[1] + p[1]) / 2], u = [(f[0] + m[0]) / 2, (f[1] + m[1]) / 2];
			} else if (r.touch0) l = r.touch0[0], u = r.touch0[1];
			else return;
			r.zoom("touch", n(y(c, l, u), r.extent, o));
		}
	}
	function te(e, ...t) {
		if (this.__zooming) {
			var n = S(this, t).event(e), r = e.changedTouches, i = r.length, a, o;
			for (TP(e), f && clearTimeout(f), f = setTimeout(function() {
				f = null;
			}, p), a = 0; a < i; ++a) o = r[a], n.touch0 && n.touch0[2] === o.identifier ? delete n.touch0 : n.touch1 && n.touch1[2] === o.identifier && delete n.touch1;
			if (n.touch1 && !n.touch0 && (n.touch0 = n.touch1, delete n.touch1), n.touch0) n.touch0[1] = this.__zoom.invert(n.touch0[0]);
			else if (n.end(), n.taps === 2 && (o = wA(o, this), Math.hypot(d[0] - o[0], d[1] - o[1]) < g)) {
				var s = SA(this).on("dblclick.zoom");
				s && s.apply(this, arguments);
			}
		}
	}
	return _.wheelDelta = function(e) {
		return arguments.length ? (r = typeof e == "function" ? e : bP(+e), _) : r;
	}, _.filter = function(t) {
		return arguments.length ? (e = typeof t == "function" ? t : bP(!!t), _) : e;
	}, _.touchable = function(e) {
		return arguments.length ? (i = typeof e == "function" ? e : bP(!!e), _) : i;
	}, _.extent = function(e) {
		return arguments.length ? (t = typeof e == "function" ? e : bP([[+e[0][0], +e[0][1]], [+e[1][0], +e[1][1]]]), _) : t;
	}, _.scaleExtent = function(e) {
		return arguments.length ? (a[0] = +e[0], a[1] = +e[1], _) : [a[0], a[1]];
	}, _.translateExtent = function(e) {
		return arguments.length ? (o[0][0] = +e[0][0], o[1][0] = +e[1][0], o[0][1] = +e[0][1], o[1][1] = +e[1][1], _) : [[o[0][0], o[0][1]], [o[1][0], o[1][1]]];
	}, _.constrain = function(e) {
		return arguments.length ? (n = e, _) : n;
	}, _.duration = function(e) {
		return arguments.length ? (s = +e, _) : s;
	}, _.interpolate = function(e) {
		return arguments.length ? (c = e, _) : c;
	}, _.on = function() {
		var e = l.on.apply(l, arguments);
		return e === l ? _ : e;
	}, _.clickDistance = function(e) {
		return arguments.length ? (h = (e = +e) * e, _) : Math.sqrt(h);
	}, _.tapDistance = function(e) {
		return arguments.length ? (g = +e, _) : g;
	}, _;
}
// src/health.js
function PP(e) {
	let t = e?.endpointHint?.suggestedHost;
	return (e?.services?.vpn?.peers || []).some((e) => e.online && (e.endpoint === t || e.endpoint === "127.0.0.1"));
}
function FP(e, t, n = () => !0) {
	return e?.checks?.find((e) => t.includes(e.code) && ["error", "warning"].includes(e.level) && n(e));
}
function IP(e, t = Date.now()) {
	let n = t - e?.receivedAt;
	if (!e?.server?.fresh || !(n < 25e3)) return {
		fresh: !1,
		status: "idle",
		metric: "No current routing evidence"
	};
	let r = (e, t) => ({
		fresh: !0,
		status: e,
		metric: t
	}), i = FP(e, [
		"firewall",
		"gateway",
		"no_answers",
		"dns_return",
		"return_traffic",
		"tcp_return"
	], (e) => e.code !== "firewall" || e.level === "error");
	if (i) return r(i.level === "error" ? "error" : "warn", i.message);
	if (!e.server.rx) return r("idle", "Waiting for client IP traffic");
	if (!e.server.tx) return r("error", "Client packets arrive; no return bytes");
	let a = e.server.counters || {};
	return a.dnsReplies || a.tcpSynAck ? r("on", "Network replies observed; not every destination verified") : r("warn", "Return bytes observed; destination reachability unverified");
}
function LP({ state: e, diag: t, inspection: n, error: r }, i = Date.now()) {
	let a = IP(t, i), o = a.fresh, s = FP(t, [
		"capture",
		"packet_store",
		"recent_capture"
	]), c = o && FP(t, ["mitm_lost"]), l = o && FP(t, ["peer_shared", "peer_clock"]), u = [
		{
			label: "Listener",
			status: o ? "on" : e?.services?.vpn?.running ? "warn" : "off",
			note: o ? "Current server heartbeat" : "No current heartbeat; start the listener and wait for readiness"
		},
		{
			label: "Tunnel",
			status: o && t.server.rx ? "on" : "idle",
			note: o && t.server.rx ? "Authenticated client IP bytes received" : "A handshake alone does not prove application traffic"
		},
		{
			label: "Return path",
			...a,
			note: a.metric
		},
		{
			label: "Capture",
			status: o && t.capture?.running && !t.capture?.failing && !s ? "on" : "warn",
			note: s?.message || (o && t.capture?.running && !t.capture?.failing ? "Packets are being captured" : "No live capture; stored rows may be history only")
		}
	], d = e?.mitm, f = o && n?.coverage?.scope === "active server session", p = f && Object.keys(n.coverage.clientTlsRejected || {}).length, m = f && n.coverage.counts?.tlsDecrypted;
	u.push({
		label: "HTTPS",
		status: c ? "error" : m && !p ? "on" : "warn",
		note: c ? c.message : p ? "Client rejected TLS; check CA trust, pinning and client certificate requirements" : d?.all_domains || d?.domains?.length ? m ? "Completed decrypted TLS observed; incompatible protocols can remain encrypted" : "Scope configured; successful TLS inspection has not been observed" : "Empty TLS scope: HTTPS passes encrypted"
	});
	let h, g;
	return r ? (h = "Control API unavailable: " + r, g = "12") : e?.initialized ? o ? a.status === "error" || a.status === "warn" ? (h = a.metric, g = "06") : l ? (h = l.message, g = "02") : c ? (h = c.message, g = "05") : u[3].status === "on" ? t.server.rx ? u[4].status === "on" ? (h = "Client traffic, network replies, capture and compatible TLS inspection observed.", g = "12") : (h = "Tunnel traffic and capture are separate from HTTPS decryption. " + u[4].note + ".", g = "05") : (h = "Listener ready. Connect vpn4hound-cli and generate traffic on that client.", g = "02") : (h = u[3].note, g = "09") : (h = "No current server heartbeat. This view may contain retained history; start/check the listener.", g = "03") : (h = e ? "Initialize the server, start its listener, then connect vpn4hound-cli on the client." : "Connecting to server controls…", g = "14"), {
		stages: u,
		message: h,
		node: g
	};
}
// src/graph.js
var RP = 1920, zP = [
	{
		id: 1,
		title: "1 · MAIN ROUTE · VPN",
		note: "Client to server and out to the Internet",
		color: "#3b9bff",
		y: 60,
		h: 300
	},
	{
		id: 2,
		title: "2 · CAPTURE & DATA",
		note: "Internal traffic capture, optional inspection, storage",
		color: "#ff8f3f",
		y: 410,
		h: 220
	},
	{
		id: 3,
		title: "3 · CONTROL & WEB",
		note: "Panel, configuration and optional proxy",
		color: "#a47bff",
		y: 680,
		h: 290
	}
], BP = {
	vpn: {
		title: "Encrypted VPN",
		color: "#3b9bff"
	},
	ip: {
		title: "IP traffic",
		color: "#19c9b2"
	},
	inspect: {
		title: "HTTP/TLS inspection",
		color: "#ff8f3f"
	},
	data: {
		title: "Data",
		color: "#a47bff"
	},
	control: {
		title: "Control / config",
		color: "#8a97a6"
	}
}, VP = (e) => (e?.services?.vpn?.peers || []).filter((e) => e.online).length, HP = (e) => !!(e?.running || e?.external), UP = (e) => (e ?? 0).toLocaleString(), WP = (e) => e >= 1048576 ? (e / 1048576).toFixed(1) + " MiB" : e >= 1024 ? (e / 1024).toFixed(1) + " KiB" : (e || 0) + " B", GP = [
	{
		id: "01",
		title: "Apps / browser",
		sub: "Normal system applications",
		icon: ED,
		layer: 1,
		host: "client",
		x: 110,
		y: 215,
		panels: [{
			t: "info",
			title: "Client side",
			rows: ({ state: e }) => [
				["Role", "Runs on the client PC"],
				["Tunnel peers online", VP(e)],
				["Proxy (optional)", e ? `${e.web.proxyHost}:${e.web.proxyPort}` : "—"]
			]
		}, { t: "ca" }]
	},
	{
		id: "02",
		title: "vpn4hound-cli",
		sub: "Full IPv4 TUN · IPv6 blocked",
		icon: _D,
		layer: 1,
		host: "client",
		x: 390,
		y: 215,
		panels: [{ t: "peers" }, {
			t: "form",
			group: "server",
			fields: ["client_dns"],
			title: "Default client DNS"
		}]
	},
	{
		id: "03",
		title: "VPN UDP listener",
		sub: "Authenticates and opens the tunnel",
		icon: zD,
		layer: 1,
		host: "server",
		x: 670,
		y: 215,
		panels: [
			{
				t: "service",
				name: "vpn"
			},
			{
				t: "form",
				group: "server",
				fields: ["listen", "subnet"],
				title: "Listener"
			},
			{
				t: "interfaces",
				service: "vpn"
			},
			{
				t: "form",
				group: "isolation",
				fields: ["isolate"],
				title: "Reach of the devices"
			},
			{ t: "peerstatus" },
			{
				t: "doc",
				kind: "policy"
			},
			{
				t: "ops",
				kind: "changes"
			}
		]
	},
	{
		id: "04",
		title: "Server TUN",
		sub: "IPv4/IPv6 interface · private network",
		icon: VD,
		layer: 1,
		host: "server",
		x: 950,
		y: 215,
		panels: [
			{
				t: "info",
				title: "Isolated network",
				rows: ({ state: e }) => [
					["Namespace", e?.services?.vpn?.networkNamespace || "starts with the listener"],
					["Server IP", e?.server?.server_ip || "—"],
					["Host routing", "unchanged"]
				]
			},
			{
				t: "form",
				group: "server",
				fields: ["iface", "mtu"],
				title: "Tunnel interface"
			},
			{ t: "privatepanel" },
			{ t: "dnsops" },
			{
				t: "doc",
				kind: "dns"
			}
		]
	},
	{
		id: "05",
		title: "Transparent MITM",
		sub: "HTTP/TLS inspection · optional",
		icon: OD,
		layer: 1,
		host: "server",
		x: 1240,
		y: 140,
		panels: [
			{
				t: "service",
				name: "mitm"
			},
			{ t: "preset" },
			{
				t: "form",
				group: "mitm",
				fields: [
					"domains",
					"all_domains",
					"bypass_domains",
					"all_tcp",
					"port",
					"upstream_cafile"
				],
				title: "TLS scope"
			},
			{
				t: "ops",
				kind: "ca"
			},
			{
				t: "open",
				label: "Open decoded HTTP",
				source: "mitm"
			}
		]
	},
	{
		id: "06",
		title: "Gateway / NAT",
		sub: "Private NAT + host egress NAT",
		icon: HD,
		layer: 1,
		host: "server",
		x: 1530,
		y: 240,
		panels: [{
			t: "info",
			title: "Egress",
			rows: ({ state: e, diag: t }) => [
				["Subnet", e?.server?.subnet || "—"],
				["Uplink", t?.server?.network?.wan || "—"],
				["DNS queries / replies", `${UP(t?.server?.counters?.dnsQueries)} / ${UP(t?.server?.counters?.dnsReplies)}`],
				["TCP SYN / SYN-ACK", `${UP(t?.server?.counters?.tcpSyn)} / ${UP(t?.server?.counters?.tcpSynAck)}`]
			]
		}, {
			t: "form",
			group: "mitm",
			fields: ["block_quic"],
			title: "Force TCP + TLS"
		}]
	},
	{
		id: "07",
		title: "Internet / destination",
		sub: "Verified real TLS",
		icon: JD,
		layer: 1,
		host: "internet",
		x: 1820,
		y: 215,
		panels: [{
			t: "form",
			group: "web",
			fields: ["socks"],
			title: "External egress"
		}, {
			t: "info",
			title: "Transport",
			rows: ({ state: e }) => [["Mode", e?.web?.transport || "—"], ["VPN verified", e?.web?.vpnVerified ? "yes" : "no (a SOCKS listener does not prove a VPN)"]]
		}]
	},
	{
		id: "16",
		title: "Security / IDS",
		sub: "Rate limits · anomalies · quarantine",
		icon: BD,
		layer: 2,
		host: "server",
		x: 390,
		y: 510,
		panels: [
			{ t: "security" },
			{ t: "sniffer" },
			{ t: "analyst" },
			{
				t: "doc",
				kind: "security"
			},
			{
				t: "doc",
				kind: "policy"
			},
			{
				t: "ops",
				kind: "changes"
			}
		]
	},
	{
		id: "09",
		title: "Packet capture",
		sub: "TCP, UDP, DNS, ICMP…",
		icon: ND,
		layer: 2,
		host: "server",
		x: 790,
		y: 510,
		panels: [
			{
				t: "info",
				title: "Capture",
				rows: ({ diag: e }) => [["Running", e?.capture?.running ? "yes" : "no"], ["Storing packets", e?.capture?.running ? e.capture.failing ? "failing" : "yes" : "—"]]
			},
			{
				t: "ops",
				kind: "evidence"
			},
			{
				t: "open",
				label: "Open packets",
				source: "packets"
			}
		]
	},
	{
		id: "10",
		title: "SQLite · packets",
		sub: "Metadata + payload when available",
		icon: yD,
		layer: 2,
		host: "server",
		x: 1080,
		y: 510,
		panels: [
			{
				t: "form",
				group: "web",
				fields: ["packets_quota_mb"],
				title: "Packet database"
			},
			{
				t: "info",
				title: "Storage quotas",
				rows: ({ diag: e }) => {
					let t = e?.storage;
					if (!t) return [["Storage", "waiting for diagnostics"]];
					let n = (e, t) => [e, t ? `${WP(t.bytes)}${t.quotaBytes ? " / " + WP(t.quotaBytes) + ` (${t.percent}%)` : ""}` : "—"];
					return [
						n("Total traffic data", t.total),
						n("Packets SQLite", t.packetDb),
						n("MITM SQLite", t.mitmDb),
						n("Evidence", t.evidence),
						["HTTP cache (memory)", t.httpCache ? `${WP(t.httpCache.bytes)} / ${WP(t.httpCache.quotaBytes)}` : "—"]
					];
				}
			},
			{ t: "datastore" },
			{
				t: "open",
				label: "Open packets",
				source: "packets"
			}
		]
	},
	{
		id: "11",
		title: "SQLite · MITM / flows",
		sub: "Decoded HTTP, connections, errors",
		icon: bD,
		layer: 2,
		host: "server",
		x: 1370,
		y: 510,
		panels: [
			{
				t: "form",
				group: "mitm",
				fields: [
					"retain_bodies",
					"body_limit",
					"record_limit",
					"db_quota_mb"
				],
				title: "Retention"
			},
			{ t: "keylog" },
			{
				t: "open",
				label: "Open decoded HTTP",
				source: "mitm"
			},
			{
				t: "open",
				label: "Open TCP / TLS connections",
				source: "flows"
			}
		]
	},
	{
		id: "12",
		title: "NDJSON logs / state",
		sub: "Counters and failures, no secrets",
		icon: GD,
		layer: 2,
		host: "server",
		x: 1660,
		y: 510,
		panels: [{ t: "checks" }, { t: "logs" }]
	},
	{
		id: "13",
		title: "Web panel + viewer",
		sub: "Shows captures and state",
		icon: jD,
		layer: 3,
		host: "server",
		x: 950,
		y: 800,
		panels: [
			{
				t: "interfaces",
				service: "panel"
			},
			{
				t: "form",
				group: "web",
				fields: ["port"],
				title: "This panel"
			},
			{
				t: "ops",
				kind: "sessions"
			},
			{
				t: "ops",
				kind: "audit"
			},
			{
				t: "open",
				label: "Open traffic table",
				source: "all"
			}
		]
	},
	{
		id: "14",
		title: "Config / peers / CA",
		sub: "Services and configuration",
		icon: gD,
		layer: 3,
		host: "server",
		x: 110,
		y: 800,
		panels: [
			{ t: "init" },
			{ t: "peers" },
			{ t: "ca" },
			{
				t: "ops",
				kind: "snapshots"
			},
			{
				t: "ops",
				kind: "changes"
			}
		]
	},
	{
		id: "15",
		title: "Explicit HTTP(S) proxy",
		sub: "Chosen interfaces · optional",
		icon: SD,
		layer: 3,
		host: "server",
		x: 330,
		y: 900,
		panels: [
			{
				t: "interfaces",
				service: "proxy"
			},
			{
				t: "form",
				group: "web",
				fields: [
					"proxy_port",
					"request_limit",
					"body_limit"
				],
				title: "Proxy capture"
			},
			{ t: "fetch" },
			{
				t: "open",
				label: "Open proxy requests",
				source: "http"
			}
		]
	}
], KP = {
	client: "CLIENT",
	server: "SERVER",
	internet: "INTERNET"
}, qP = [
	{
		from: "01",
		to: "02",
		kind: "ip",
		label: "client traffic"
	},
	{
		from: "02",
		to: "03",
		kind: "vpn",
		label: "Encrypted VPN · UDP 51821",
		both: !0
	},
	{
		from: "03",
		to: "04",
		kind: "ip",
		label: "internal IP packets"
	},
	{
		from: "04",
		to: "05",
		kind: "inspect",
		label: "selected TCP"
	},
	{
		from: "04",
		to: "06",
		kind: "ip",
		label: "rest of the traffic"
	},
	{
		from: "05",
		to: "06",
		kind: "inspect"
	},
	{
		from: "06",
		to: "07",
		kind: "ip",
		label: "IP egress; app encryption may remain",
		both: !0
	},
	{
		from: "04",
		to: "09",
		kind: "ip",
		label: "copy of the internal IP traffic"
	},
	{
		from: "09",
		to: "10",
		kind: "ip",
		label: "transported IP"
	},
	{
		from: "05",
		to: "11",
		kind: "inspect",
		label: "selected TCP/TLS only (after MITM)"
	},
	{
		from: "03",
		to: "12",
		kind: "control",
		label: "operational telemetry"
	},
	{
		from: "03",
		to: "16",
		kind: "control",
		label: "verdicts · alerts"
	},
	{
		from: "16",
		to: "12",
		kind: "control"
	},
	{
		from: "05",
		to: "12",
		kind: "control"
	},
	{
		from: "09",
		to: "12",
		kind: "control"
	},
	{
		from: "10",
		to: "13",
		kind: "data",
		label: "packet data"
	},
	{
		from: "11",
		to: "13",
		kind: "data",
		label: "MITM data"
	},
	{
		from: "12",
		to: "13",
		kind: "data",
		label: "logs and state"
	},
	{
		from: "13",
		to: "14",
		kind: "control",
		label: "management",
		both: !0
	},
	{
		from: "13",
		to: "03",
		kind: "control",
		label: "start / stop own services"
	},
	{
		from: "13",
		to: "05",
		kind: "control"
	},
	{
		from: "14",
		to: "01",
		kind: "control",
		label: "public CA · explicit trust"
	},
	{
		from: "14",
		to: "02",
		kind: "control",
		label: "peer.json"
	},
	{
		from: "01",
		to: "15",
		kind: "inspect",
		label: "browser proxy (optional)"
	},
	{
		from: "15",
		to: "13",
		kind: "inspect",
		label: "HTTP captures in memory"
	},
	{
		from: "15",
		to: "07",
		kind: "ip",
		label: "proxy upstream via host routing",
		both: !0,
		route: "hv"
	}
];
function JP(e, { state: t, diag: n, inspection: r, packets: i, now: a }) {
	let o = t?.services?.vpn, s = t?.services?.mitm, c = !!t?.initialized, l = r?.coverage?.counts || {}, u = n?.checks || [], d = (e, t) => ({
		status: e,
		metric: t
	});
	switch (e) {
		case "01": return d(VP(t) ? "on" : "idle", VP(t) ? `${VP(t)} peer online` : "no tunnel");
		case "02": return (o?.peers || []).some((e) => e.shared || e.clockBehind) ? d("error", "a device needs attention") : d(VP(t) ? "on" : "idle", `${t?.peers?.length ?? 0} peer profiles`);
		case "03": return d(c ? HP(o) ? "on" : "off" : "warn", c ? `UDP ${t.server.listen}` : "not initialized");
		case "04": return d(o?.networkNamespace ? "on" : "off", t?.server?.iface ? `${t.server.iface} · MTU ${t.server.mtu}` : "—");
		case "05": return d(HP(s) ? "on" : "off", t ? t.mitm.all_domains ? "all TLS domains" : `${t.mitm.domains.length} TLS domains` : "—");
		case "06": return d(o?.networkNamespace ? "on" : "off", t?.server?.subnet ? `NAT · ${t.server.subnet}` : "—");
		case "07": return IP(n, a);
		case "09": return IP(n, a).fresh ? d(n?.capture?.failing ? "error" : n?.capture?.running ? "on" : "off", n?.capture?.running ? "capturing" : "idle") : d("idle", "capture status unverified");
		case "10": return d(i?.available ? "on" : "off", i?.available ? `${UP(i.total)} pkts · ${WP(i.totalBytes)}` : "no database");
		case "11": return d(l.failed ? "warn" : l.tlsDecrypted ? "on" : "idle", `${UP(l.tlsDecrypted)} opened · ${UP(l.failed)} failed`);
		case "12": {
			let e = u.filter((e) => e.level === "error").length, t = u.filter((e) => e.level === "warning").length;
			return d(e ? "error" : t ? "warn" : u.length ? "on" : "idle", u.length ? `${e} errors · ${t} warnings` : "—");
		}
		case "13": return d("on", t ? `127.0.0.1:${t.web.inspectorPort}` : "—");
		case "14": return d(c ? "on" : "warn", c ? `${t.peers.length} peers · CA ready` : "initialize server");
		case "15": return d("on", t ? `${t.web.proxyHost}:${t.web.proxyPort}` : "—");
		case "16": {
			let e = o?.security;
			return e ? e.error ? d("error", "security.json refused") : e.holds ? d("warn", `${e.holds} held · ${e.alerts} alerts`) : d(e.high ? "warn" : "on", `${e.alerts} alerts${e.high ? ` · ${e.high} high` : ""}`) : d("idle", "starts with the listener");
		}
		default: return d("idle", "");
	}
}
// src/schema.js
var YP = (e) => String(e).split(/[,\n]/).map((e) => e.trim()).filter(Boolean), XP = {
	toForm: (e) => (e || []).join(", "),
	toApi: YP
}, ZP = {
	toForm: (e) => (e || []).join("\n"),
	toApi: YP
}, QP = {
	toForm: (e) => e / 1024,
	toApi: (e) => Number(e) * 1024
}, $P = { toApi: (e) => Number(e) }, eF = {
	server: {
		path: "/api/manage/server",
		read: (e) => e.server,
		locked: (e) => e.services.vpn.running || e.services.vpn.external ? "Stop the listener to edit server settings." : "",
		fields: {
			listen: {
				label: "UDP listen",
				hint: "host:port the VPN accepts clients on",
				placeholder: "0.0.0.0:51821"
			},
			subnet: {
				label: "VPN subnet",
				hint: "Peers cannot exist when this changes",
				placeholder: "10.77.0.0/24"
			},
			iface: {
				label: "Server TUN interface",
				maxlength: 15
			},
			mtu: {
				label: "MTU",
				type: "number",
				min: 576,
				max: 9e3,
				...$P
			},
			client_dns: {
				label: "Default client DNS",
				hint: "Comma separated; applies to new peers",
				placeholder: "1.1.1.1, 9.9.9.9",
				...XP
			}
		}
	},
	isolation: {
		path: "/api/manage/server",
		read: (e) => ({ isolate: e.server?.isolate ?? !1 }),
		fields: { isolate: {
			label: "Devices reach only the Internet",
			type: "switch",
			hint: "Not each other, nor this computer, nor the networks around it. A running server applies it in seconds."
		} }
	},
	mitm: {
		path: "/api/manage/mitm",
		read: (e) => e.mitm,
		fields: {
			domains: {
				label: "TLS domains to decrypt",
				type: "lines",
				hint: "One per line. Clients must trust the public CA.",
				placeholder: "example.com",
				...ZP
			},
			all_domains: {
				label: "Inspect all compatible TLS domains",
				type: "switch"
			},
			bypass_domains: {
				label: "Never decrypt (pass through)",
				type: "lines",
				hint: "Always forwarded encrypted, even with all domains on; subdomains included. Keeps your own tools working.",
				placeholder: "anthropic.com",
				...ZP
			},
			all_tcp: {
				label: "Inspect all VPN TCP ports",
				type: "switch",
				hint: "Off = ports 80 and 443 only"
			},
			retain_bodies: {
				label: "Retain bounded bodies in SQLite",
				type: "switch",
				hint: "Bodies may contain secrets"
			},
			body_limit: {
				label: "MITM body limit (KiB)",
				type: "number",
				min: 1,
				max: 256,
				...QP
			},
			db_quota_mb: {
				label: "MITM database quota (MiB)",
				type: "number",
				min: 16,
				max: 1048576,
				hint: "Oldest metadata, then oldest bodies, are evicted above this size",
				...$P
			},
			record_limit: {
				label: "Records retained",
				type: "number",
				min: 200,
				max: 5e3,
				hint: "200–5000 decoded HTTP + connection records kept in SQLite",
				...$P
			},
			block_quic: {
				label: "Block QUIC (UDP 443) and DoT (TCP 853)",
				type: "switch",
				hint: "Apps fall back to TCP+TLS so MITM can open them. Restart MITM to apply."
			},
			port: {
				label: "Transparent MITM port",
				type: "number",
				min: 1024,
				max: 65535,
				...$P
			},
			upstream_cafile: {
				label: "Upstream CA file",
				placeholder: "System trust by default"
			}
		}
	},
	web: {
		path: "/api/manage/web",
		read: (e) => ({
			socks: e.web.socks || "",
			request_limit: e.web.requestLimit,
			body_limit: e.web.bodyLimit,
			packets_quota_mb: e.web.packetsQuotaMb,
			port: e.web.nextPort || e.web.inspectorPort,
			proxy_port: e.web.nextProxyPort || e.web.proxyPort
		}),
		fields: {
			socks: {
				label: "External SOCKS",
				hint: "Blank = direct. A SOCKS listener does not prove a VPN.",
				placeholder: "127.0.0.1:49152"
			},
			request_limit: {
				label: "Proxy requests retained",
				type: "number",
				min: 10,
				max: 500,
				...$P
			},
			body_limit: {
				label: "Proxy body limit (KiB)",
				type: "number",
				min: 1,
				max: 256,
				...QP,
				hint: "Requests × body limit ≤ 16 MiB"
			},
			packets_quota_mb: {
				label: "Packet database quota (MiB)",
				type: "number",
				min: 16,
				max: 102400,
				hint: "The oldest packets are deleted above this size",
				...$P
			},
			port: {
				label: "Panel port (next launch)",
				type: "number",
				min: 1024,
				max: 65535,
				...$P
			},
			proxy_port: {
				label: "Proxy port (next launch)",
				type: "number",
				min: 1024,
				max: 65535,
				...$P
			}
		}
	}
}, tF = { class: "v4h-panel" }, nF = { class: "v4h-panel-head" }, rF = { class: "v4h-fields" }, iF = { class: "v4h-actions" }, aF = {
	__name: "ConfigForm",
	props: {
		group: String,
		fields: Array,
		title: String
	},
	setup(e) {
		let t = e, n = X(() => eF[t.group]), r = /* @__PURE__ */ Zt({}), i = /* @__PURE__ */ N(!1), a = X(() => t.fields.map((e) => ({
			key: e,
			...n.value.fields[e]
		}))), o = X(() => {
			if (!cO.state) return null;
			let e = n.value.read(cO.state);
			return Object.fromEntries(a.value.map(({ key: t, toForm: n }) => [t, n ? n(e[t]) : e[t] ?? ""]));
		}), s = X(() => cO.state && n.value.locked?.(cO.state) || ""), c = X(() => o.value ? a.value.filter(({ key: e }) => String(r[e] ?? "") !== String(o.value[e] ?? "")) : []);
		z(o, (e, t) => {
			if (e) for (let { key: n } of a.value) n in r && String(r[n]) !== String(t?.[n] ?? r[n]) || (r[n] = e[n]);
		}, { immediate: !0 });
		async function l() {
			i.value = !0;
			let e = Object.fromEntries(c.value.map(({ key: e, toApi: t }) => [e, t ? t(r[e]) : typeof r[e] == "string" ? r[e].trim() : r[e]]));
			if (await hO(n.value.path, e)) for (let { key: e } of a.value) r[e] = o.value?.[e] ?? r[e];
			i.value = !1;
		}
		let u = () => {
			for (let { key: e } of c.value) r[e] = o.value[e];
		};
		return (t, n) => {
			let o = B("v-chip"), d = B("v-alert"), f = B("v-switch"), p = B("v-textarea"), m = B("v-text-field"), h = B("v-btn");
			return H(), U("section", tF, [
				G("div", nF, [G("h3", null, M(e.title), 1), c.value.length ? (H(), W(o, {
					key: 0,
					size: "x-small",
					color: "warning",
					variant: "tonal"
				}, {
					default: R(() => [q(M(c.value.length) + " unsaved", 1)]),
					_: 1
				})) : J("", !0)]),
				s.value ? (H(), W(d, {
					key: 0,
					type: "info",
					variant: "tonal",
					density: "compact",
					class: "mb-3"
				}, {
					default: R(() => [q(M(s.value), 1)]),
					_: 1
				})) : J("", !0),
				G("div", rF, [(H(!0), U(V, null, ma(a.value, (e) => (H(), U(V, { key: e.key }, [e.type === "switch" ? (H(), W(f, {
					key: 0,
					modelValue: r[e.key],
					"onUpdate:modelValue": (t) => r[e.key] = t,
					label: e.label,
					hint: e.hint,
					"persistent-hint": "",
					color: "primary",
					disabled: !!s.value || !F(cO).state,
					inset: ""
				}, null, 8, [
					"modelValue",
					"onUpdate:modelValue",
					"label",
					"hint",
					"disabled"
				])) : e.type === "lines" ? (H(), W(p, {
					key: 1,
					modelValue: r[e.key],
					"onUpdate:modelValue": (t) => r[e.key] = t,
					label: e.label,
					hint: e.hint,
					placeholder: e.placeholder,
					rows: "4",
					"auto-grow": "",
					"persistent-hint": "",
					disabled: !!s.value || !F(cO).state
				}, null, 8, [
					"modelValue",
					"onUpdate:modelValue",
					"label",
					"hint",
					"placeholder",
					"disabled"
				])) : (H(), W(m, {
					key: 2,
					modelValue: r[e.key],
					"onUpdate:modelValue": (t) => r[e.key] = t,
					label: e.label,
					hint: e.hint,
					placeholder: e.placeholder,
					type: e.type || "text",
					min: e.min,
					max: e.max,
					maxlength: e.maxlength,
					"persistent-hint": "",
					disabled: !!s.value || !F(cO).state
				}, null, 8, [
					"modelValue",
					"onUpdate:modelValue",
					"label",
					"hint",
					"placeholder",
					"type",
					"min",
					"max",
					"maxlength",
					"disabled"
				]))], 64))), 128))]),
				G("div", iF, [K(h, {
					color: "primary",
					loading: i.value,
					disabled: !c.value.length || !!s.value,
					onClick: l
				}, {
					default: R(() => [...n[0] ||= [q("Save", -1)]]),
					_: 1
				}, 8, ["loading", "disabled"]), K(h, {
					variant: "text",
					disabled: !c.value.length,
					onClick: u
				}, {
					default: R(() => [...n[1] ||= [q("Revert", -1)]]),
					_: 1
				}, 8, ["disabled"])])
			]);
		};
	}
}, oF = [
	{
		value: "all",
		title: "Recent mix",
		hint: "Recent sample: up to 200 matching packets plus retained MITM/flow/proxy records. Choose VPN packets for full stored history."
	},
	{
		value: "packets",
		title: "VPN packets",
		hint: "Packet history · filters search SQLite, including older captures."
	},
	{
		value: "mitm",
		title: "MITM HTTP",
		hint: "Decoded transparent HTTP · latest 200 retained records."
	},
	{
		value: "flows",
		title: "TCP / TLS",
		hint: "Completed connections · latest 200 records. Active connections appear when they close."
	},
	{
		value: "http",
		title: "Proxy HTTP",
		hint: "Explicit browser proxy and Fetch · bounded in-memory requests."
	}
], sF = {
	packets: "PKT",
	mitm: "MITM",
	flows: "FLOW",
	http: "PROXY"
}, cF = (e, t) => e ? `${e}${t ? ":" + t : ""}` : "—", lF = new Intl.DateTimeFormat(void 0, {
	hour12: !1,
	hour: "2-digit",
	minute: "2-digit",
	second: "2-digit",
	fractionalSecondDigits: 3
}), uF = new Intl.DateTimeFormat(), dF = new Intl.DateTimeFormat(void 0, {
	dateStyle: "medium",
	timeStyle: "medium"
});
function fF(e) {
	let t = e.created_at ?? e.timestamp ?? e.time;
	return typeof t == "number" ? t * 1e3 : Date.parse(t) || 0;
}
function pF(e, t) {
	let n = "", r = 0;
	if (e.url) try {
		let t = new URL(e.url);
		n = t.hostname, r = Number(t.port) || (t.protocol === "https:" ? 443 : t.protocol === "http:" ? 80 : 0);
	} catch {}
	let i = fF(e);
	return {
		...e,
		uid: t + ":" + e.id,
		src: t,
		kind: sF[t],
		time: i,
		clock: i ? lF.format(i) : "—",
		day: i ? uF.format(i) : "—",
		dateLabel: i ? dF.format(i) : "—",
		protocol: t === "packets" ? e.proto : e.method || "TCP",
		host: t === "packets" ? e.domain || "" : e.sni || n,
		source: t === "packets" ? cF(e.src_ip, e.src_port) : e.client || e.method || "—",
		destination: t === "packets" ? cF(e.dst_ip, e.dst_port) : n || "—",
		length: t === "packets" ? e.length : (e.upBytes || 0) + (e.downBytes || 0),
		summary: e.summary || e.url || e.mode || "",
		urlPort: r,
		state: t === "packets" ? "" : e.error || (e.status >= 400 ? "HTTP error" : e.mode?.includes("passthrough") || e.mode === "encrypted tunnel" ? "Encrypted" : e.mode?.includes("decrypted") ? "Decrypted" : e.mode === "HTTP plaintext" ? "Plaintext HTTP" : e.status ? `HTTP ${e.status}` : "Raw TCP")
	};
}
var mF = () => ({
	q: "",
	protocol: [],
	ip: "",
	src: "",
	dst: "",
	port: "",
	window: "all",
	since: "",
	until: "",
	min_bytes: "",
	max_bytes: "",
	state: "all",
	host: "",
	status: "",
	not_protocol: [],
	not_ip: "",
	not_port: "",
	not_host: "",
	not_status: "",
	not_q: ""
});
function hF(e, t = Date.now()) {
	return {
		since: e.window === "all" ? e.since ? new Date(e.since).toISOString() : "" : (/* @__PURE__ */ new Date(t - Number(e.window) * 6e4)).toISOString(),
		until: e.until ? new Date(e.until).toISOString() : ""
	};
}
var gF = {
	created_at: "created_at",
	protocol: "proto",
	proto: "proto",
	source: "src_ip",
	src_ip: "src_ip",
	destination: "dst_ip",
	dst_ip: "dst_ip",
	length: "length"
};
function _F(e, t, n, r, i = Date.now()) {
	let a = new URLSearchParams({
		page: t,
		limit: n,
		sort: gF[r[0]?.key] || "created_at",
		order: r[0]?.order || "desc"
	});
	for (let [t, n] of Object.entries({
		...e,
		...hF(e, i)
	})) {
		if ([
			"window",
			"state",
			"status",
			"not_status"
		].includes(t)) continue;
		let e = Array.isArray(n) ? n.join(",") : String(n ?? "").trim();
		e !== "" && a.set(t, e);
	}
	return a;
}
function vF(e, t) {
	let n = String(t).trim().toLowerCase(), r = Number(e.status) || 0;
	if (n === "error") return !!e.error || r >= 400;
	let i = n.match(/^(\d)xx$/);
	if (i) return Math.floor(r / 100) === Number(i[1]);
	let a = n.match(/^(>=|<=|>|<|=)?(\d{3})$/);
	if (!a) return !0;
	let o = Number(a[2]);
	return r > 0 && {
		">=": r >= o,
		"<=": r <= o,
		">": r > o,
		"<": r < o,
		"=": r === o
	}[a[1] || "="];
}
function yF(e, t, n = Date.now()) {
	let { since: r, until: i } = hF(t, n), a = String(t.q || "").trim().toLowerCase();
	return e.filter((e) => {
		let n = [
			e.summary,
			e.host,
			e.source,
			e.destination,
			e.protocol,
			e.mode
		].join(" ").toLowerCase(), o = String(t.ip || "").trim(), s = String(t.src || "").trim(), c = String(t.dst || "").trim(), l = String(t.host || "").trim().toLowerCase();
		if (a && !n.includes(a) || l && !`${e.host || ""} ${e.destination} ${e.summary} ${e.url || ""}`.toLowerCase().includes(l) || t.status && !vF(e, t.status)) return !1;
		let u = String(t.not_host || "").trim().toLowerCase(), d = String(t.not_q || "").toLowerCase().split(/\s+/).filter(Boolean);
		if (t.not_protocol?.includes(e.protocol?.toLowerCase()) || t.not_ip && [
			e.src_ip,
			e.dst_ip,
			e.client,
			e.destination
		].includes(String(t.not_ip).trim()) || t.not_port && [
			e.src_port,
			e.dst_port,
			e.urlPort
		].includes(Number(t.not_port)) || u && `${e.host || ""} ${e.destination} ${e.summary} ${e.url || ""}`.toLowerCase().includes(u) || d.some((e) => n.includes(e)) || t.not_status && e.status && vF(e, t.not_status) || t.protocol.length && !t.protocol.includes(e.protocol?.toLowerCase()) || o && ![
			e.src_ip,
			e.dst_ip,
			e.client,
			e.destination
		].includes(o) || s && (e.src_ip || e.client) !== s || c && (e.dst_ip || e.destination) !== c || t.port && ![
			e.src_port,
			e.dst_port,
			e.urlPort
		].includes(Number(t.port)) || r && e.time < Date.parse(r) || i && e.time > Date.parse(i) || t.min_bytes !== "" && e.length < Number(t.min_bytes) || t.max_bytes !== "" && e.length > Number(t.max_bytes)) return !1;
		let f = t.state;
		return f === "all" || f === "opened" && (e.state === "Decrypted" || e.state === "Plaintext HTTP") || f === "failed" && (e.error || e.status >= 400) || f === "encrypted" && e.state === "Encrypted" || f === "decrypted" && e.state === "Decrypted" || f === "success" && e.status >= 200 && e.status < 400;
	});
}
function bF(e, t) {
	let { key: n = "created_at", order: r = "desc" } = t[0] || {};
	return [...e].sort((e, t) => {
		let i = n === "created_at" ? e.time : e[n], a = n === "created_at" ? t.time : t[n];
		return ((typeof i == "number" && typeof a == "number" ? i - a : String(i ?? "").localeCompare(String(a ?? ""))) || e.id - t.id) * (r === "desc" ? -1 : 1);
	});
}
function xF(e) {
	let t = [
		"id",
		"kind",
		"created_at",
		"protocol",
		"source",
		"destination",
		"length",
		"status",
		"summary",
		"state"
	], n = (e) => {
		let t = String(e ?? "");
		return /^[=+@\-\t\r\n]/.test(t) && (t = "'" + t), "\"" + t.replaceAll("\"", "\"\"") + "\"";
	};
	return [t.join(","), ...e.map((e) => t.map((t) => n(t === "created_at" ? new Date(e.time).toISOString() : e[t])).join(","))].join("\r\n");
}
function SF(e) {
	return e >= 1048576 ? `${(e / 1048576).toFixed(1)} MiB` : e >= 1024 ? `${(e / 1024).toFixed(1)} KiB` : `${e || 0} B`;
}
var CF = {
	proto: "protocol",
	protocol: "protocol",
	method: "protocol",
	ip: "ip",
	src: "src",
	dst: "dst",
	port: "port",
	host: "host",
	domain: "host",
	url: "host",
	status: "status",
	code: "status",
	state: "state",
	last: "window",
	since: "window",
	size: "size",
	bytes: "size",
	len: "size",
	in: "source",
	type: "source"
}, wF = [
	"all",
	"opened",
	"failed",
	"encrypted",
	"decrypted",
	"success"
], TF = (e) => e.replace(/^"|"$/g, "");
function EF(e) {
	return [...String(e || "").matchAll(/(-?)([a-z_]+):("[^"]*"|\S*)|"[^"]*"|\S+/gi)].map((e) => {
		let t = e[2] && CF[e[2].toLowerCase()];
		return t ? {
			raw: e[0],
			key: e[2].toLowerCase(),
			field: t,
			value: TF(e[3]),
			neg: !!e[1]
		} : {
			raw: e[0],
			key: null,
			field: null,
			value: TF(e[0])
		};
	});
}
var DF = {
	protocol: "not_protocol",
	ip: "not_ip",
	port: "not_port",
	host: "not_host",
	status: "not_status"
}, OF = /^(error|\dxx|(>=|<=|>|<|=)?\d{3})$/i;
function kF(e) {
	let t = mF(), n = [], r = [], i = [], a = null, o = (e) => Math.min(65535, Number(e));
	for (let s of EF(e)) {
		let { field: e, value: c } = s, l = (e) => i.push(`${s.raw}: ${e}`);
		if (!e) s.raw.length > 1 && s.raw.startsWith("-") && !s.raw.startsWith("-\"") ? r.push(s.raw.slice(1)) : n.push(c);
		else if (!c) l("missing value");
		else if (e === "status" && !OF.test(c)) l("use 404, >=400, 5xx or error");
		else if (s.neg) {
			let n = DF[e];
			n ? e === "protocol" ? t.not_protocol.push(...c.toLowerCase().split(",").filter(Boolean)) : t[n] = c : l("only proto, ip, port, host, status and plain words can be excluded");
		} else if (e === "protocol") t.protocol.push(...c.toLowerCase().split(",").filter(Boolean));
		else if (e === "state") wF.includes(c.toLowerCase()) ? t.state = c.toLowerCase() : l("use " + wF.join(", "));
		else if (e === "window") {
			let e = c.match(/^(\d+)([mhd])$/i);
			e ? t.window = String(Number(e[1]) * {
				m: 1,
				h: 60,
				d: 1440
			}[e[2].toLowerCase()]) : l("use 15m, 2h or 1d");
		} else if (e === "size") {
			let e = c.match(/^(>=|<=|>|<)?(\d+)(?:-(\d+))?$/);
			e ? e[3] ? (t.min_bytes = o(e[2]), t.max_bytes = o(e[3])) : e[1]?.startsWith(">") ? t.min_bytes = o(e[2]) + +(e[1] === ">") : e[1]?.startsWith("<") ? t.max_bytes = Math.max(0, o(e[2]) - +(e[1] === "<")) : t.min_bytes = t.max_bytes = o(e[2]) : l("use >500, <=1000, 100-500 or 512");
		} else e === "source" ? oF.some((e) => e.value === c.toLowerCase()) ? a = c.toLowerCase() : l("use " + oF.map((e) => e.value).join(", ")) : t[e] = c;
	}
	return t.q = n.join(" "), t.not_q = r.join(" "), {
		filters: t,
		source: a,
		issues: i
	};
}
var AF = (e) => EF(e).filter((e) => e.field), jF = (e, t) => String(e).replace(t, " ").replace(/\s+/g, " ").trim();
function MF(e, t, n) {
	let r = EF(e).filter((e) => e.key !== t || e.neg).map((e) => e.raw);
	return n !== "" && n != null && r.push(`${t}:${/\s/.test(n) ? `"${n}"` : n}`), r.join(" ");
}
var NF = (e, t, n) => EF(e).some((e) => e.key === t && !e.neg && e.value.toLowerCase().split(",").includes(String(n).toLowerCase())), PF = (e, t, n) => NF(e, t, n) ? MF(e, t, "") : MF(e, t, n);
function FF(e) {
	let t = String(e || "").match(/[0-9a-f]{2}/gi) || [], n = [];
	for (let e = 0; e < t.length; e += 16) {
		let r = t.slice(e, e + 16), i = r.map((e) => {
			let t = parseInt(e, 16);
			return t >= 32 && t < 127 ? String.fromCharCode(t) : ".";
		}).join("");
		n.push(`${e.toString(16).padStart(8, "0")}  ${r.join(" ").padEnd(47)}  ${i}`);
	}
	return n.join("\n");
}
var IF = 131072;
function LF(e, t = IF) {
	let n = [], r = "";
	for (let i of e.split(/\r?\n/)) !i || i.startsWith("#") || i.length > t || (r.length + i.length + 1 > t && (n.push(r), r = ""), r += i + "\n");
	return r ? [...n, r] : n;
}
// src/PeersPanel.vue
var RF = { class: "v4h-panel" }, zF = { class: "v4h-panel-head" }, BF = { class: "v4h-peer-main" }, VF = { class: "v4h-muted" }, HF = { class: "v4h-muted v4h-mono" }, UF = {
	key: 0,
	class: "v4h-muted v4h-mono"
}, WF = { class: "v4h-peer-actions" }, GF = {
	key: 1,
	class: "v4h-muted"
}, KF = {
	key: 2,
	class: "v4h-fields v4h-subform"
}, qF = { class: "v4h-actions" }, JF = { class: "v4h-actions" }, YF = {
	__name: "PeersPanel",
	setup(e) {
		let t = /* @__PURE__ */ Zt({
			name: "",
			endpoint: ""
		}), n = /* @__PURE__ */ Zt({
			name: "",
			endpoint: "",
			dns: ""
		}), r = /* @__PURE__ */ N(!1), i = /* @__PURE__ */ N(null), a = /* @__PURE__ */ N(!1), o = X(() => cO.state?.peers || []), s = (e) => cO.state?.services?.vpn?.peers?.find((t) => t.name === e);
		z(X(() => cO.state?.endpointHint ? `${cO.state.endpointHint.suggestedHost || ""}:${cO.state.endpointHint.suggestedPort}`.replace(/^:/, "") : ""), (e) => {
			!t.endpoint && e && (t.endpoint = e);
		}, { immediate: !0 });
		async function c() {
			a.value = !0, await hO("/api/manage/peers", {
				name: t.name.trim(),
				endpoint: t.endpoint.trim()
			}) && (t.name = ""), a.value = !1;
		}
		function l(e) {
			Object.assign(n, {
				name: e.name,
				endpoint: e.endpoint,
				dns: e.dns.join(", ")
			}), r.value = !0;
		}
		async function u() {
			await hO(`/api/manage/peers/${encodeURIComponent(n.name)}/edit`, {
				endpoint: n.endpoint.trim(),
				dns: n.dns.split(/[,\n]/).map((e) => e.trim()).filter(Boolean)
			}) && (r.value = !1);
		}
		let d = [
			"off",
			"admin",
			"operator",
			"analyst",
			"auditor"
		], f = (e, t) => hO(`/api/manage/peers/${encodeURIComponent(e.name)}/edit`, { panel: t });
		async function p() {
			let e = i.value;
			i.value = null, await hO(`/api/manage/peers/${encodeURIComponent(e)}/remove`, { confirm: e });
		}
		return (e, m) => {
			let h = B("v-chip"), g = B("v-alert"), _ = B("v-select"), v = B("v-icon"), y = B("v-btn"), b = B("v-text-field"), x = B("v-card-text"), S = B("v-spacer"), C = B("v-card-actions"), w = B("v-card"), T = B("v-dialog");
			return H(), U("section", RF, [
				G("div", zF, [m[8] ||= G("h3", null, "Peers", -1), K(h, {
					size: "x-small",
					variant: "tonal"
				}, {
					default: R(() => [q(M(o.value.length) + " profiles", 1)]),
					_: 1
				})]),
				F(cO).state && !F(cO).state.initialized ? (H(), W(g, {
					key: 0,
					type: "warning",
					variant: "tonal",
					density: "compact"
				}, {
					default: R(() => [...m[9] ||= [q("Initialize the server first (Config node).", -1)]]),
					_: 1
				})) : J("", !0),
				(H(!0), U(V, null, ma(o.value, (e) => (H(), U("div", {
					key: e.name,
					class: "v4h-peer"
				}, [G("div", BF, [G("span", { class: j(["v4h-dot", s(e.name)?.online ? "on" : "off"]) }, null, 2), G("div", null, [
					G("strong", null, M(e.name), 1),
					G("span", VF, " · " + M(e.ip), 1),
					G("div", HF, M(e.endpoint) + " · full tunnel", 1),
					s(e.name) ? (H(), U("div", UF, "rx " + M(F(SF)(s(e.name).rx)) + " · tx " + M(F(SF)(s(e.name).tx)), 1)) : J("", !0),
					s(e.name)?.shared ? (H(), W(h, {
						key: 1,
						size: "x-small",
						color: "error",
						variant: "tonal"
					}, {
						default: R(() => [...m[10] ||= [q("Profile in use on two computers: create one for each", -1)]]),
						_: 1
					})) : J("", !0),
					s(e.name)?.clockBehind ? (H(), W(h, {
						key: 2,
						size: "x-small",
						color: "error",
						variant: "tonal"
					}, {
						default: R(() => [...m[11] ||= [q("Refused: its clock is behind its last connection", -1)]]),
						_: 1
					})) : J("", !0),
					K(_, {
						class: "v4h-peer-role",
						"model-value": e.panel || "off",
						items: d,
						label: "Panel in the tunnel",
						density: "compact",
						"hide-details": e.trustsPanel,
						"persistent-hint": "",
						hint: e.trustsPanel ? "" : "Download the profile again so it carries the panel CA",
						"onUpdate:modelValue": (t) => f(e, t)
					}, null, 8, [
						"model-value",
						"hide-details",
						"hint",
						"onUpdate:modelValue"
					])
				])]), G("div", WF, [
					K(y, {
						icon: "",
						size: "small",
						variant: "text",
						href: `/api/manage/peers/${encodeURIComponent(e.name)}/download`,
						download: `${e.name}.json`,
						"aria-label": "Download peer profile",
						title: "Download peer.json"
					}, {
						default: R(() => [K(v, { icon: F(xD) }, null, 8, ["icon"])]),
						_: 1
					}, 8, ["href", "download"]),
					K(y, {
						icon: "",
						size: "small",
						variant: "text",
						"aria-label": "Edit peer",
						onClick: (t) => l(e)
					}, {
						default: R(() => [K(v, { icon: F(FD) }, null, 8, ["icon"])]),
						_: 1
					}, 8, ["onClick"]),
					K(y, {
						icon: "",
						size: "small",
						variant: "text",
						color: "error",
						"aria-label": "Remove peer",
						onClick: (t) => i.value = e.name
					}, {
						default: R(() => [K(v, { icon: F(KD) }, null, 8, ["icon"])]),
						_: 1
					}, 8, ["onClick"])
				])]))), 128)),
				F(cO).state && !o.value.length ? (H(), U("p", GF, "No peers yet. Create one below.")) : J("", !0),
				r.value ? (H(), U("div", KF, [
					K(b, {
						modelValue: n.name,
						"onUpdate:modelValue": m[0] ||= (e) => n.name = e,
						label: "Peer",
						readonly: ""
					}, null, 8, ["modelValue"]),
					K(b, {
						modelValue: n.endpoint,
						"onUpdate:modelValue": m[1] ||= (e) => n.endpoint = e,
						label: "Server endpoint"
					}, null, 8, ["modelValue"]),
					K(b, {
						modelValue: n.dns,
						"onUpdate:modelValue": m[2] ||= (e) => n.dns = e,
						label: "DNS servers",
						placeholder: "1.1.1.1, 9.9.9.9",
						hint: "Keys are preserved. Download the profile again after saving.",
						"persistent-hint": ""
					}, null, 8, ["modelValue"]),
					G("div", qF, [K(y, {
						color: "primary",
						onClick: u
					}, {
						default: R(() => [...m[12] ||= [q("Save endpoint", -1)]]),
						_: 1
					}), K(y, {
						variant: "text",
						onClick: m[3] ||= (e) => r.value = !1
					}, {
						default: R(() => [...m[13] ||= [q("Cancel", -1)]]),
						_: 1
					})])
				])) : J("", !0),
				G("form", {
					class: "v4h-fields v4h-subform",
					onSubmit: du(c, ["prevent"])
				}, [
					K(b, {
						modelValue: t.name,
						"onUpdate:modelValue": m[4] ||= (e) => t.name = e,
						label: "New peer name",
						placeholder: "phone",
						maxlength: "64",
						hint: "One profile for each computer",
						"persistent-hint": "",
						disabled: !F(cO).state?.initialized
					}, null, 8, ["modelValue", "disabled"]),
					K(b, {
						modelValue: t.endpoint,
						"onUpdate:modelValue": m[5] ||= (e) => t.endpoint = e,
						label: "Reachable server endpoint",
						placeholder: "192.168.1.50:51821",
						hint: "Server IP/domain and UDP port clients can reach",
						"persistent-hint": "",
						disabled: !F(cO).state?.initialized
					}, null, 8, ["modelValue", "disabled"]),
					G("div", JF, [K(y, {
						color: "primary",
						type: "submit",
						loading: a.value,
						disabled: !t.name || !t.endpoint
					}, {
						default: R(() => [...m[14] ||= [q("Create full-tunnel peer", -1)]]),
						_: 1
					}, 8, ["loading", "disabled"])])
				], 32),
				K(T, {
					"model-value": !!i.value,
					"max-width": "420",
					"onUpdate:modelValue": m[7] ||= (e) => i.value = null
				}, {
					default: R(() => [K(w, { title: "Remove peer?" }, {
						default: R(() => [K(x, null, {
							default: R(() => [
								m[15] ||= q("This revokes server access for ", -1),
								G("strong", null, M(i.value), 1),
								m[16] ||= q(".", -1)
							]),
							_: 1
						}), K(C, null, {
							default: R(() => [
								K(S),
								K(y, {
									variant: "text",
									onClick: m[6] ||= (e) => i.value = null
								}, {
									default: R(() => [...m[17] ||= [q("Cancel", -1)]]),
									_: 1
								}),
								K(y, {
									color: "error",
									onClick: p
								}, {
									default: R(() => [...m[18] ||= [q("Remove", -1)]]),
									_: 1
								})
							]),
							_: 1
						})]),
						_: 1
					})]),
					_: 1
				}, 8, ["model-value"])
			]);
		};
	}
}, XF = {
	key: 0,
	class: "v4h-panel"
}, ZF = { class: "v4h-panel-head" }, QF = {
	key: 0,
	class: "v4h-muted"
}, $F = {
	key: 1,
	class: "v4h-panel"
}, eI = {
	key: 0,
	class: "v4h-fields v4h-row2"
}, tI = { class: "v4h-pre" }, nI = {
	__name: "LogsPanel",
	props: { mode: {
		type: String,
		default: "logs"
	} },
	setup(e) {
		let t = e, n = /* @__PURE__ */ N("vpn"), r = /* @__PURE__ */ N(""), i = /* @__PURE__ */ N("all"), a = /* @__PURE__ */ N("INFO"), o = /* @__PURE__ */ N([]), s = /* @__PURE__ */ N(!1), c;
		async function l() {
			if (!(s.value || t.mode !== "logs")) {
				s.value = !0;
				try {
					if (n.value === "events") {
						let e = await YD(`/api/manage/events?component=${i.value}&level=${a.value}&limit=100`);
						o.value = e.rows.map(({ time: e, level: t, component: n, event: r, ...i }) => `${e} ${t} ${n} ${r} ${JSON.stringify(i)}`);
					} else r.value = (await YD("/api/manage/logs/" + n.value)).text;
				} catch (e) {
					ZD(e.message, "error");
				} finally {
					s.value = !1;
				}
			}
		}
		z([
			n,
			i,
			a
		], l), Qi(() => {
			t.mode === "logs" ? (l(), c = setInterval(() => {
				document.hidden || l();
			}, 5e3)) : dO("diag");
		}), na(() => clearInterval(c));
		let u = {
			ok: "success",
			warning: "warning",
			error: "error",
			info: "info"
		};
		return (t, s) => {
			let c = B("v-btn"), l = B("v-chip"), d = B("v-tab"), f = B("v-tabs"), p = B("v-select");
			return e.mode === "checks" ? (H(), U("section", XF, [
				G("div", ZF, [s[4] ||= G("h3", null, "Traffic path checks", -1), K(c, {
					size: "x-small",
					variant: "text",
					href: "/api/manage/diagnostics",
					download: "vpn4hound-server-diagnostics.json"
				}, {
					default: R(() => [...s[3] ||= [q("Download report", -1)]]),
					_: 1
				})]),
				F(cO).diag ? J("", !0) : (H(), U("p", QF, "Loading diagnostics…")),
				(H(!0), U(V, null, ma(F(cO).diag?.checks, (e) => (H(), U("div", {
					key: e.code,
					class: "v4h-check"
				}, [K(l, {
					size: "x-small",
					color: u[e.level],
					variant: "tonal"
				}, {
					default: R(() => [q(M(e.level), 1)]),
					_: 2
				}, 1032, ["color"]), G("span", null, M(e.message), 1)]))), 128))
			])) : (H(), U("section", $F, [
				s[8] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Logs & events")], -1),
				K(f, {
					modelValue: n.value,
					"onUpdate:modelValue": s[0] ||= (e) => n.value = e,
					density: "compact",
					color: "primary"
				}, {
					default: R(() => [
						K(d, { value: "vpn" }, {
							default: R(() => [...s[5] ||= [q("VPN log", -1)]]),
							_: 1
						}),
						K(d, { value: "mitm" }, {
							default: R(() => [...s[6] ||= [q("MITM log", -1)]]),
							_: 1
						}),
						K(d, { value: "events" }, {
							default: R(() => [...s[7] ||= [q("Events", -1)]]),
							_: 1
						})
					]),
					_: 1
				}, 8, ["modelValue"]),
				n.value === "events" ? (H(), U("div", eI, [K(p, {
					modelValue: i.value,
					"onUpdate:modelValue": s[1] ||= (e) => i.value = e,
					label: "Component",
					items: [
						{
							title: "All",
							value: "all"
						},
						{
							title: "Web",
							value: "web"
						},
						{
							title: "VPN server",
							value: "vpn"
						},
						{
							title: "Capture",
							value: "capture"
						},
						{
							title: "MITM",
							value: "mitm"
						}
					]
				}, null, 8, ["modelValue"]), K(p, {
					modelValue: a.value,
					"onUpdate:modelValue": s[2] ||= (e) => a.value = e,
					label: "Minimum level",
					items: [
						{
							title: "Info",
							value: "INFO"
						},
						{
							title: "Warning",
							value: "WARNING"
						},
						{
							title: "Error",
							value: "ERROR"
						}
					]
				}, null, 8, ["modelValue"])])) : J("", !0),
				G("pre", tI, M(n.value === "events" ? o.value.join("\n") || "No events at this level yet." : r.value || "No log yet."), 1)
			]));
		};
	}
}, rI = { class: "v4h-panel" }, iI = { class: "v4h-panel-head" }, aI = { class: "v4h-statusline" }, oI = { class: "v4h-actions" }, sI = {
	__name: "OpenAllPanel",
	setup(e) {
		let t = X(() => cO.state?.mitm), n = X(() => cO.state?.services), r = X(() => !!(t.value?.all_domains && t.value?.all_tcp && t.value?.retain_bodies)), i = /* @__PURE__ */ N(!1), a = X(() => PP(cO.state));
		async function o() {
			i.value = !0, await hO("/api/manage/mitm", {
				all_domains: !0,
				all_tcp: !0,
				retain_bodies: !0
			}) && (n.value?.vpn?.networkNamespace ? await hO(`/api/manage/services/mitm/${n.value.mitm.running ? "restart" : "start"}`) : (ZD("TLS scope saved. The listener is not ready; start/check node 03, then start MITM. No TLS traffic is being opened yet.", "warning"), tO("03"))), i.value = !1;
		}
		return (e, s) => {
			let c = B("v-chip"), l = B("v-alert"), u = B("v-btn");
			return H(), U("section", rI, [
				G("div", iI, [s[0] ||= G("h3", null, "Inspect compatible traffic", -1), K(c, {
					size: "x-small",
					variant: "tonal",
					color: r.value ? "info" : "warning"
				}, {
					default: R(() => [q(M(r.value ? "scope configured" : "scope limited"), 1)]),
					_: 1
				}, 8, ["color"])]),
				s[5] ||= G("p", { class: "v4h-muted" }, "Requests inspection of compatible TLS on selected TCP ports and keeps bounded bodies. Scope is not proof of decryption: clients must trust the public CA, and the never-decrypt list still applies. TLS 1.2 and older, QUIC (see Gateway node), pinning and app-level encryption can remain closed.", -1),
				a.value ? (H(), W(l, {
					key: 0,
					type: "warning",
					variant: "tonal",
					density: "compact",
					class: "mb-3"
				}, {
					default: R(() => [...s[1] ||= [q("A connected peer arrives from this server's address. If it shares this PC, browsers and other local applications also cross MITM and need explicit CA trust. The panel's own proxy trusts its public CA locally; no system trust store is changed.", -1)]]),
					_: 1
				})) : J("", !0),
				G("div", aI, [
					K(c, {
						size: "small",
						variant: "tonal",
						color: t.value?.all_domains ? "success" : void 0
					}, {
						default: R(() => [...s[2] ||= [q("all domains", -1)]]),
						_: 1
					}, 8, ["color"]),
					K(c, {
						size: "small",
						variant: "tonal",
						color: t.value?.all_tcp ? "success" : void 0
					}, {
						default: R(() => [...s[3] ||= [q("all TCP ports", -1)]]),
						_: 1
					}, 8, ["color"]),
					K(c, {
						size: "small",
						variant: "tonal",
						color: t.value?.retain_bodies ? "success" : void 0
					}, {
						default: R(() => [...s[4] ||= [q("bodies kept", -1)]]),
						_: 1
					}, 8, ["color"]),
					K(c, {
						size: "small",
						variant: "tonal",
						color: n.value?.mitm?.running ? "success" : void 0
					}, {
						default: R(() => [q("MITM " + M(n.value?.mitm?.running ? "running" : "stopped"), 1)]),
						_: 1
					}, 8, ["color"])
				]),
				G("div", oI, [K(u, {
					color: "primary",
					loading: i.value,
					disabled: !F(cO).state?.initialized,
					onClick: o
				}, {
					default: R(() => [q(M(n.value?.mitm?.running ? "Apply and restart MITM" : "Apply and start MITM"), 1)]),
					_: 1
				}, 8, ["loading", "disabled"])]),
				s[6] ||= G("p", { class: "v4h-muted v4h-note" }, "Bodies may contain passwords and tokens. Only use this with clients you operate. Starting MITM needs the listener running; otherwise only the scope is saved.", -1)
			]);
		};
	}
}, cI = { class: "v4h-panel" }, lI = "# System store and curl\nsudo cp vpn4hound-server-ca.pem /usr/local/share/ca-certificates/vpn4hound.crt && sudo update-ca-certificates\n\n# Chrome / Chromium (NSS, needs libnss3-tools)\ncertutil -A -n Vpn4Hound -t \"C,,\" -i vpn4hound-server-ca.pem -d sql:$HOME/.pki/nssdb\n\n# Firefox (replace <profile>)\ncertutil -A -n Vpn4Hound -t \"C,,\" -i vpn4hound-server-ca.pem -d sql:$HOME/.mozilla/firefox/<profile>\n\n# Node.js tools such as Claude Code (no system store needed)\nexport NODE_EXTRA_CA_CERTS=$HOME/vpn4hound-server-ca.pem\n\n# One-off check\ncurl --cacert vpn4hound-server-ca.pem https://example.com", uI = {
	__name: "CaPanel",
	setup(e) {
		let t = X(() => Object.entries(cO.inspection?.coverage?.clientTlsRejected || {}));
		return (e, n) => {
			let r = B("v-btn"), i = B("v-alert");
			return H(), U("section", cI, [
				n[1] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Public CA · client trust")], -1),
				K(r, {
					color: "primary",
					href: "/ca.pem",
					download: "vpn4hound-server-ca.pem"
				}, {
					default: R(() => [...n[0] ||= [q("Download public CA", -1)]]),
					_: 1
				}),
				(H(!0), U(V, null, ma(t.value, ([e, t]) => (H(), W(i, {
					key: e,
					type: "warning",
					variant: "tonal",
					density: "compact",
					class: "mt-3"
				}, {
					default: R(() => [q(M(e) + " refused " + M(t) + " handshakes: the CA is not trusted there, or the app pins its certificate.", 1)]),
					_: 2
				}, 1024))), 128)),
				G("pre", { class: "v4h-pre" }, M(lI)),
				n[2] ||= G("p", { class: "v4h-muted v4h-note" }, "Never share the CA key: only this public certificate is downloadable. Remove it from the client when you finish testing.", -1)
			]);
		};
	}
}, dI = { class: "v4h-panel" }, fI = { class: "v4h-panel-head" }, pI = { class: "v4h-actions" }, mI = "# Export the session secrets of the app you want to read\nSSLKEYLOGFILE=$HOME/v4h-keys.log firefox\nSSLKEYLOGFILE=$HOME/v4h-keys.log curl https://example.com\nchromium --ssl-key-log-file=$HOME/v4h-keys.log", hI = {
	__name: "KeylogPanel",
	setup(e) {
		let t = /* @__PURE__ */ N(null), n = /* @__PURE__ */ N(!1);
		async function r() {
			try {
				t.value = await YD("/api/manage/keylog");
			} catch (e) {
				ZD(e.message, "error");
			}
		}
		async function i(e) {
			let r = e.target.files?.[0];
			if (e.target.value = "", r) {
				if (r.size > 5242880) return ZD("The key log must be at most 5 MiB.", "error");
				n.value = !0;
				try {
					let e = LF(await r.text());
					if (!e.length) throw Error("No key log lines found.");
					for (let n of e) t.value = await YD("/api/manage/keylog", { text: n });
					ZD(t.value.message, "success"), dO("state");
				} catch (e) {
					ZD(e.message, "error");
				}
				n.value = !1;
			}
		}
		async function a() {
			try {
				await YD("/api/manage/keylog", { clear: !0 }), ZD("Key log removed from the server.", "success"), r();
			} catch (e) {
				ZD(e.message, "error");
			}
		}
		return Qi(r), (e, r) => {
			let o = B("v-chip"), s = B("v-btn");
			return H(), U("section", dI, [
				G("div", fI, [r[0] ||= G("h3", null, "TLS key log", -1), K(o, {
					size: "x-small",
					variant: "tonal",
					color: t.value?.secrets ? "success" : void 0
				}, {
					default: R(() => [q(M(t.value ? `${t.value.secrets} secrets · ${t.value.connections} connections` : "…"), 1)]),
					_: 1
				}, 8, ["color"])]),
				r[3] ||= G("p", { class: "v4h-muted" }, "Opens encrypted connections that stay outside the MITM scope, even when the app pins its certificate: the app itself exports its session keys. TLS 1.2 / 1.3 over TCP only; QUIC is not covered.", -1),
				r[4] ||= G("ol", { class: "v4h-steps" }, [
					G("li", null, [
						q("Leave the app's domain out of the MITM scope and keep "),
						G("strong", null, "Retain bounded bodies"),
						q(" on with the largest limit (Retention card).")
					]),
					G("li", null, "Run the app with the command below and use it."),
					G("li", null, [
						q("Upload the key log here, then open the TCP / TLS row and press "),
						G("strong", null, "Decrypt with key log"),
						q(".")
					])
				], -1),
				G("pre", { class: "v4h-pre" }, M(mI)),
				G("div", pI, [K(s, {
					color: "primary",
					loading: n.value,
					tag: "label"
				}, {
					default: R(() => [r[1] ||= q("Upload key log", -1), G("input", {
						type: "file",
						accept: ".log,.txt,text/plain",
						hidden: "",
						onChange: i
					}, null, 32)]),
					_: 1
				}, 8, ["loading"]), K(s, {
					disabled: !t.value?.secrets,
					onClick: a
				}, {
					default: R(() => [...r[2] ||= [q("Remove from server", -1)]]),
					_: 1
				}, 8, ["disabled"])]),
				r[5] ||= G("p", { class: "v4h-muted v4h-note" }, "Secrets are stored 0600 on this server and are never sent back to the browser. Only connections whose bytes were retained can be opened.", -1)
			]);
		};
	}
}, gI = { class: "v4h-panel" }, _I = { class: "v4h-panel-head" }, vI = { class: "v4h-muted" }, yI = { class: "v4h-actions" }, bI = { class: "v4h-pre" }, xI = { class: "v4h-pre" }, SI = {
	__name: "DocPanel",
	props: { kind: String },
	setup(e) {
		let t = e, n = {
			policy: {
				path: "/api/manage/policy",
				file: "policy.json",
				title: "Security policy",
				note: "Per-device rules enforced on peer egress within 3 s. New rules apply to new flows; terminate: true also cuts existing ones. Invalid documents never replace the active policy.",
				example: {
					default: "allow",
					groups: { kids: ["phone"] },
					rules: [{
						id: "no-smb",
						priority: 100,
						action: "drop",
						peers: ["@kids"],
						proto: ["tcp"],
						ports: [[445, 445]],
						reason: "block SMB"
					}, {
						id: "lan-ok",
						priority: 90,
						action: "allow",
						peers: ["phone"],
						dst: ["192.168.0.0/16"]
					}]
				}
			},
			dns: {
				path: "/api/manage/dns",
				file: "dns.json",
				title: "Server DNS",
				note: "Answers UDP 53 on the server VPN address. Peers get <peer>.<suffix> records automatically; the private zone never goes upstream. Set Default client DNS to the server IP so new peers use it.",
				example: {
					enabled: !0,
					suffix: "vpn4hound.internal",
					upstreams: ["1.1.1.1", "9.9.9.9"],
					timeout: 2,
					block_rebinding: !0,
					enforce: !0,
					cache: {
						size: 4096,
						min_ttl: 0,
						max_ttl: 3600,
						negative_ttl: 30
					},
					records: [{
						name: "nas.vpn4hound.internal",
						type: "A",
						value: "10.77.0.50",
						ttl: 300
					}],
					rules: [
						{
							suffix: "ads.example",
							action: "deny",
							priority: 100
						},
						{
							suffix: "corp.example",
							action: "upstream",
							upstream: "10.0.0.53"
						},
						{
							suffix: "needed.example",
							action: "allow",
							priority: 200
						}
					],
					blocklists: [
						{
							id: "malware",
							url: "https://urlhaus.abuse.ch/downloads/hostfile/",
							category: "malware"
						},
						{
							id: "ads",
							url: "https://raw.githubusercontent.com/StevenBlack/hosts/master/hosts",
							category: "ads",
							alert: !1
						},
						{
							id: "own",
							file: "/etc/vpn4hound/own-blocklist.txt",
							category: "custom",
							devices: ["phone"]
						}
					]
				}
			},
			security: {
				path: "/api/manage/security",
				file: "security.json",
				title: "Rate limits, detection and responses",
				note: "Applied by the server inside the tunnel within 3 s: per-device rate limits, anomaly detectors (port scans, floods, upload volume, DNS tunnels, beaconing, failed handshakes…) and the automatic response. The response is off until \"enabled\": true; SSH and DNS of this server are always reachable. ACL rules stay in the Security policy (policy.json).",
				example: null
			}
		}, r = X(() => n[t.kind]), i = /* @__PURE__ */ N(""), a = /* @__PURE__ */ N(null), o = /* @__PURE__ */ N(""), s = /* @__PURE__ */ N(null), c = /* @__PURE__ */ N(!1), l = /* @__PURE__ */ N(""), u = /* @__PURE__ */ N(null);
		function d() {
			try {
				return l.value = "", JSON.parse(i.value || "{}");
			} catch (e) {
				return l.value = "Invalid JSON: " + e.message, null;
			}
		}
		async function f() {
			try {
				let e = await YD(r.value.path);
				i.value = JSON.stringify(e.document || {}, null, 2), a.value = e.active ?? null, e.example && (u.value = e.example);
			} catch (e) {
				ZD(e.message, "error");
			}
		}
		async function p(e) {
			let t = d();
			if (t) {
				c.value = !0;
				try {
					e === "apply" ? (s.value = await YD(r.value.path, { document: t }), ZD(s.value.message || "Saved.", "success")) : e === "simulate" ? s.value = await YD("/api/manage/policy/simulate", { document: t }) : (s.value = await YD("/api/manage/changes", {
						file: r.value.file,
						document: t,
						reason: o.value
					}), ZD(`Staged ${s.value.id}. Activate it in Staged changes.`, "success"));
				} catch (e) {
					ZD(e.message, "error");
				}
				c.value = !1, e === "apply" && f();
			}
		}
		let m = () => {
			i.value = JSON.stringify(r.value.example || u.value || {}, null, 2);
		};
		return Qi(f), (t, n) => {
			let u = B("v-btn"), h = B("v-textarea"), g = B("v-text-field");
			return H(), U("section", gI, [
				G("div", _I, [G("h3", null, M(r.value.title), 1), K(u, {
					size: "x-small",
					variant: "text",
					onClick: f
				}, {
					default: R(() => [...n[5] ||= [q("Reload", -1)]]),
					_: 1
				})]),
				G("p", vI, M(r.value.note), 1),
				K(h, {
					modelValue: i.value,
					"onUpdate:modelValue": n[0] ||= (e) => i.value = e,
					label: r.value.file,
					rows: "10",
					"auto-grow": "",
					class: "v4h-mono",
					spellcheck: "false",
					"error-messages": l.value,
					onBlur: d
				}, null, 8, [
					"modelValue",
					"label",
					"error-messages"
				]),
				K(g, {
					modelValue: o.value,
					"onUpdate:modelValue": n[1] ||= (e) => o.value = e,
					label: "Reason (recorded with staged changes)",
					density: "compact"
				}, null, 8, ["modelValue"]),
				G("div", yI, [
					K(u, {
						color: "primary",
						loading: c.value,
						onClick: n[2] ||= (e) => p("stage")
					}, {
						default: R(() => [...n[6] ||= [q("Stage + watchdog", -1)]]),
						_: 1
					}, 8, ["loading"]),
					K(u, {
						loading: c.value,
						onClick: n[3] ||= (e) => p("apply")
					}, {
						default: R(() => [...n[7] ||= [q("Apply now", -1)]]),
						_: 1
					}, 8, ["loading"]),
					e.kind === "policy" ? (H(), W(u, {
						key: 0,
						loading: c.value,
						onClick: n[4] ||= (e) => p("simulate")
					}, {
						default: R(() => [...n[8] ||= [q("Simulate", -1)]]),
						_: 1
					}, 8, ["loading"])) : J("", !0),
					K(u, {
						variant: "text",
						onClick: m
					}, {
						default: R(() => [...n[9] ||= [q("Insert example", -1)]]),
						_: 1
					})
				]),
				n[12] ||= G("p", { class: "v4h-muted v4h-note" }, "Stage + watchdog: validated, then activated manually with a 30 s health window that rolls back automatically. Apply now: snapshot only.", -1),
				s.value ? (H(), U(V, { key: 0 }, [n[10] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Result")], -1), G("pre", bI, M(JSON.stringify(s.value, null, 2)), 1)], 64)) : J("", !0),
				a.value ? (H(), U(V, { key: 1 }, [n[11] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Running server")], -1), G("pre", xI, M(JSON.stringify(a.value, null, 2)), 1)], 64)) : J("", !0)
			]);
		};
	}
}, CI = { class: "v4h-panel" }, wI = { class: "v4h-panel-head" }, TI = {
	key: 1,
	class: "v4h-muted"
}, EI = { class: "v4h-kv" }, DI = { class: "v4h-muted" }, OI = { class: "v4h-pre" }, kI = { class: "v4h-fields" }, AI = { class: "v4h-actions" }, jI = {
	key: 0,
	class: "v4h-muted"
}, MI = { class: "v4h-kv" }, NI = {
	key: 0,
	class: "v4h-muted"
}, PI = { class: "v4h-kv" }, FI = { class: "v4h-fields" }, II = { class: "v4h-actions" }, LI = { class: "v4h-kv" }, RI = {
	key: 4,
	class: "v4h-pre"
}, zI = { class: "v4h-pre" }, BI = { class: "v4h-actions" }, VI = {
	__name: "OpsPanel",
	props: { kind: String },
	setup(e) {
		let t = e, n = {
			changes: "Staged changes & watchdog",
			evidence: "Evidence (PCAP)",
			snapshots: "Configuration snapshots",
			sessions: "Sessions & invites",
			audit: "Audit log",
			ca: "CA rotation"
		}, r = /* @__PURE__ */ N(null), i = /* @__PURE__ */ N(!1), a = /* @__PURE__ */ N(""), o = /* @__PURE__ */ N("analyst"), s = /* @__PURE__ */ Zt({
			reason: "",
			peer: "",
			format: "pcapng",
			redaction: "payload",
			alert_id: ""
		}), c = (e) => e ? new Date(typeof e == "number" ? e * 1e3 : Date.parse(e)).toLocaleString() : "—", l = (e) => e >= 1048576 ? (e / 1048576).toFixed(1) + " MiB" : ((e || 0) / 1024).toFixed(1) + " KiB", u = {
			changes: "/api/manage/changes",
			evidence: "/api/manage/evidence",
			snapshots: "/api/manage/snapshots",
			sessions: "/api/manage/sessions",
			audit: "/api/manage/audit?limit=100",
			ca: "/api/manage/ca"
		};
		async function d() {
			try {
				r.value = await YD(u[t.kind]);
			} catch (e) {
				r.value = null, ZD(e.message, "error");
			}
		}
		async function f(e, t, n) {
			if (n && !window.confirm(n)) return null;
			i.value = !0;
			try {
				let n = await YD(e, t);
				return ZD(n.message || "Done.", "success"), await d(), dO("state"), n;
			} catch (e) {
				return ZD(e.message, "error"), null;
			} finally {
				i.value = !1;
			}
		}
		let p = (e) => f("/api/manage/changes/activate", {
			id: e,
			confirm: "activate"
		}, `Activate ${e}? The watchdog rolls it back if health checks fail within 30 s.`), m = (e) => f("/api/manage/snapshots/restore", {
			id: e,
			confirm: "restore"
		}, `Restore snapshot ${e}? The current state is snapshotted first; restart services afterwards.`), h = (e) => f("/api/manage/evidence/delete", {
			id: e,
			confirm: "delete"
		}, `Delete evidence ${e}? This cannot be undone.`), g = (e) => f("/api/manage/sessions/revoke", {
			id: e,
			confirm: "revoke"
		}, e === "others" ? "Revoke every other session and pending invite?" : "Revoke this session?"), _ = (e) => f("/api/manage/ca", {
			step: e,
			confirm: "rotate"
		}, `CA rotation: ${e}? Clients must trust the new CA before activation.`);
		async function v() {
			let e = {
				reason: s.reason,
				format: s.format,
				redaction: s.redaction
			};
			s.peer && (e.peer = s.peer), s.alert_id && (e.alert_id = s.alert_id), await f("/api/manage/evidence", e);
		}
		async function y() {
			let e = await f("/api/manage/sessions", { role: o.value });
			e && (a.value = location.origin + e.path);
		}
		return Qi(d), (t, u) => {
			let f = B("v-btn"), b = B("v-alert"), x = B("v-text-field"), S = B("v-select");
			return H(), U("section", CI, [G("div", wI, [G("h3", null, M(n[e.kind]), 1), K(f, {
				size: "x-small",
				variant: "text",
				onClick: d
			}, {
				default: R(() => [...u[10] ||= [q("Refresh", -1)]]),
				_: 1
			})]), e.kind === "changes" ? (H(), U(V, { key: 0 }, [
				r.value?.window ? (H(), W(b, {
					key: 0,
					type: r.value.window.state === "rolled_back" ? "error" : r.value.window.state === "passed" ? "success" : "info",
					variant: "tonal",
					density: "compact",
					class: "mb-3"
				}, {
					default: R(() => [q(M(r.value.window.file) + " · " + M(r.value.window.state) + M(r.value.window.reason_failed ? " — " + r.value.window.reason_failed : "") + " · snapshot " + M(r.value.window.snapshot), 1)]),
					_: 1
				}, 8, ["type"])) : J("", !0),
				r.value?.staged?.length ? J("", !0) : (H(), U("p", TI, "Nothing staged. Use “Stage + watchdog” in the Security policy or Server DNS cards.")),
				G("dl", EI, [(H(!0), U(V, null, ma(r.value?.staged, (e) => (H(), U(V, { key: e.id }, [G("dt", null, M(e.file), 1), G("dd", null, [q(M(e.id) + " · " + M(e.reason || "no reason") + " ", 1), K(f, {
					size: "x-small",
					color: "primary",
					loading: i.value,
					onClick: (t) => p(e.id)
				}, {
					default: R(() => [...u[11] ||= [q("Activate", -1)]]),
					_: 1
				}, 8, ["loading", "onClick"])])], 64))), 128))]),
				G("details", null, [G("summary", DI, "History (" + M(r.value?.history?.length || 0) + ")", 1), G("pre", OI, M((r.value?.history || []).map((e) => `${c(e.time)}  ${e.event}  ${e.file || ""}  ${e.id || ""}  ${e.result || ""}`).join("\n")), 1)]),
				u[12] ||= G("p", { class: "v4h-muted v4h-note" }, "Optional probes: watchdog.json in the configuration home, {\"tcp\": [\"host:port\"], \"https\": [\"https://host/\"]}. Only probes that passed before activation count.", -1)
			], 64)) : e.kind === "evidence" ? (H(), U(V, { key: 1 }, [
				G("div", kI, [
					K(x, {
						modelValue: s.reason,
						"onUpdate:modelValue": u[0] ||= (e) => s.reason = e,
						label: "Reason"
					}, null, 8, ["modelValue"]),
					K(S, {
						modelValue: s.peer,
						"onUpdate:modelValue": u[1] ||= (e) => s.peer = e,
						items: ["", ...(F(cO).state?.peers || []).map((e) => e.name)],
						label: "Peer (blank = all)"
					}, null, 8, ["modelValue", "items"]),
					K(S, {
						modelValue: s.format,
						"onUpdate:modelValue": u[2] ||= (e) => s.format = e,
						items: ["pcapng", "pcap"],
						label: "Format"
					}, null, 8, ["modelValue"]),
					K(S, {
						modelValue: s.redaction,
						"onUpdate:modelValue": u[3] ||= (e) => s.redaction = e,
						items: ["payload", "none"],
						label: "Redaction",
						hint: "payload zeroes transport data, keeps headers",
						"persistent-hint": ""
					}, null, 8, ["modelValue"]),
					K(x, {
						modelValue: s.alert_id,
						"onUpdate:modelValue": u[4] ||= (e) => s.alert_id = e,
						label: "Alert id (optional)"
					}, null, 8, ["modelValue"])
				]),
				G("div", AI, [K(f, {
					color: "primary",
					loading: i.value,
					disabled: !F(cO).state?.services?.vpn?.running,
					onClick: v
				}, {
					default: R(() => [...u[13] ||= [q("Seal 30 s before + 60 s after", -1)]]),
					_: 1
				}, 8, ["loading", "disabled"])]),
				r.value?.evidence?.length ? J("", !0) : (H(), U("p", jI, "No evidence sealed yet.")),
				G("dl", MI, [(H(!0), U(V, null, ma(r.value?.evidence, (e) => (H(), U(V, { key: e.id }, [G("dt", null, M(c(e.trigger)), 1), G("dd", null, [
					q(M(e.packets) + " pkts · " + M(l(e.bytes)) + " · " + M(e.format || "pcap") + M(e.truncated ? " · truncated" : "") + " · " + M(e.reason) + " ", 1),
					K(f, {
						size: "x-small",
						variant: "text",
						href: `/api/manage/evidence/${e.id}.${e.format || "pcap"}`,
						download: `${e.id}.${e.format || "pcap"}`
					}, {
						default: R(() => [...u[14] ||= [q("Download", -1)]]),
						_: 1
					}, 8, ["href", "download"]),
					K(f, {
						size: "x-small",
						variant: "text",
						color: "error",
						onClick: (t) => h(e.id)
					}, {
						default: R(() => [...u[15] ||= [q("Delete", -1)]]),
						_: 1
					}, 8, ["onClick"])
				])], 64))), 128))]),
				u[16] ||= G("p", { class: "v4h-muted v4h-note" }, "Needs the listener running. Files are hashed (SHA-256 in the manifest); downloads are re-verified and audited. When the quota is full new captures are refused, never rotated.", -1)
			], 64)) : e.kind === "snapshots" ? (H(), U(V, { key: 2 }, [
				r.value?.snapshots?.length ? J("", !0) : (H(), U("p", NI, "No snapshots yet; one is taken before every configuration change.")),
				G("dl", PI, [(H(!0), U(V, null, ma(r.value?.snapshots, (e) => (H(), U(V, { key: e.id }, [G("dt", null, M(c(e.created)), 1), G("dd", null, [q(M(e.reason) + " · " + M(e.author) + " · " + M(Object.keys(e.files || {}).length) + " files ", 1), K(f, {
					size: "x-small",
					variant: "text",
					loading: i.value,
					onClick: (t) => m(e.id)
				}, {
					default: R(() => [...u[17] ||= [q("Restore", -1)]]),
					_: 1
				}, 8, ["loading", "onClick"])])], 64))), 128))]),
				u[18] ||= G("p", { class: "v4h-muted v4h-note" }, "Without the panel: vpn4hound-server snapshots list | restore ID. The CA and the TLS key log are never snapshotted.", -1)
			], 64)) : e.kind === "sessions" ? (H(), U(V, { key: 3 }, [
				G("div", FI, [K(S, {
					modelValue: o.value,
					"onUpdate:modelValue": u[5] ||= (e) => o.value = e,
					items: [
						"analyst",
						"operator",
						"auditor",
						"admin"
					],
					label: "Invite role"
				}, null, 8, ["modelValue"])]),
				G("div", II, [K(f, {
					color: "primary",
					loading: i.value,
					onClick: y
				}, {
					default: R(() => [...u[19] ||= [q("Create one-time invite (10 min)", -1)]]),
					_: 1
				}, 8, ["loading"]), K(f, { onClick: u[6] ||= (e) => g("others") }, {
					default: R(() => [...u[20] ||= [q("Revoke all others", -1)]]),
					_: 1
				})]),
				a.value ? (H(), W(x, {
					key: 0,
					"model-value": a.value,
					label: "Invite URL (shown once)",
					readonly: "",
					class: "v4h-mono"
				}, null, 8, ["model-value"])) : J("", !0),
				G("dl", LI, [(H(!0), U(V, null, ma(r.value?.sessions, (e) => (H(), U(V, { key: e.id }, [G("dt", null, M(e.role) + M(e.current ? " (you)" : ""), 1), G("dd", null, [q(M(e.id) + M(e.via ? " · by " + e.via : "") + " · seen " + M(c(e.seen)) + " ", 1), e.current ? J("", !0) : (H(), W(f, {
					key: 0,
					size: "x-small",
					variant: "text",
					onClick: (t) => g(e.id)
				}, {
					default: R(() => [...u[21] ||= [q("Revoke", -1)]]),
					_: 1
				}, 8, ["onClick"]))])], 64))), 128))]),
				u[22] ||= G("p", { class: "v4h-muted v4h-note" }, "operator: telemetry, evidence, start/stop · analyst: telemetry, evidence · auditor: telemetry, audit log. Optional MFA: set VPN4HOUND_MFA_SECRET before launching. Root can open an admin session with the one-time link of vpn4hound-server code.", -1)
			], 64)) : e.kind === "audit" ? (H(), U("pre", RI, M((r.value?.events || []).slice().reverse().map((e) => `${e.ts}  ${e.role || "-"}  ${e.result}  ${e.action}${e.reason ? "  " + e.reason : ""}`).join("\n") || "No audit events."), 1)) : e.kind === "ca" ? (H(), U(V, { key: 5 }, [
				G("pre", zI, M(r.value ? JSON.stringify(r.value, null, 2) : "Loading…"), 1),
				G("div", BI, [
					K(f, {
						loading: i.value,
						onClick: u[7] ||= (e) => _("prepare")
					}, {
						default: R(() => [...u[23] ||= [q("1 · Prepare next CA", -1)]]),
						_: 1
					}, 8, ["loading"]),
					K(f, {
						href: "/ca-next.pem",
						download: "vpn4hound-server-ca-next.pem"
					}, {
						default: R(() => [...u[24] ||= [q("Download next CA", -1)]]),
						_: 1
					}),
					K(f, {
						loading: i.value,
						onClick: u[8] ||= (e) => _("activate")
					}, {
						default: R(() => [...u[25] ||= [q("2 · Activate", -1)]]),
						_: 1
					}, 8, ["loading"]),
					K(f, {
						loading: i.value,
						onClick: u[9] ||= (e) => _("retire")
					}, {
						default: R(() => [...u[26] ||= [q("3 · Retire previous", -1)]]),
						_: 1
					}, 8, ["loading"])
				]),
				u[27] ||= G("p", { class: "v4h-muted v4h-note" }, "Install the next CA on clients before activating it. Restart MITM and this panel after each step. Expired or mismatched CAs fail closed.", -1)
			], 64)) : J("", !0)]);
		};
	}
}, HI = { class: "v4h-panel" }, UI = { class: "v4h-panel-head" }, WI = { class: "v4h-kv" }, GI = { class: "v4h-mono" }, KI = {
	key: 0,
	class: "v4h-muted"
}, qI = {
	key: 1,
	class: "v4h-muted"
}, JI = { class: "v4h-kv" }, YI = { class: "v4h-kv" }, XI = { class: "v4h-mono" }, ZI = { class: "v4h-fields" }, QI = { class: "v4h-actions" }, $I = {
	key: 2,
	class: "v4h-muted"
}, eL = {
	key: 3,
	class: "v4h-muted"
}, tL = { key: 0 }, nL = { class: "v4h-muted v4h-mono" }, rL = {
	__name: "SecurityPanel",
	setup(e) {
		let t = /* @__PURE__ */ N(null), n = /* @__PURE__ */ N([]), r = /* @__PURE__ */ N(!1), i = /* @__PURE__ */ N(!1), a = /* @__PURE__ */ Zt({
			peer: "",
			action: "quarantine",
			seconds: 600,
			reason: ""
		}), o = {
			high: "error",
			medium: "warning",
			low: "info"
		}, s = (e) => e ? (/* @__PURE__ */ new Date(e * 1e3)).toLocaleString() : "—", c = X(() => t.value?.active || null), l = X(() => (cO.state?.peers || []).map((e) => e.name)), u = (e) => Object.entries(e.details || {}).map(([e, t]) => `${e}: ${t}`).join(" · "), d = X(() => Object.entries(c.value?.counts || {}).map(([e, t]) => `${e} ${t}`).join(" · ") || "none"), f = X(() => Object.entries(c.value?.dropped || {}).map(([e, t]) => `${e} ${t}`).join(" · ") || "none");
		async function p() {
			try {
				t.value = await YD("/api/manage/security");
			} catch (e) {
				ZD(e.message, "error");
			}
			try {
				n.value = (await YD("/api/manage/alerts?limit=50")).alerts, r.value = !1;
			} catch {
				r.value = !0, n.value = c.value?.alerts || [];
			}
		}
		async function m(e, t, n) {
			if (!n || window.confirm(n)) {
				i.value = !0;
				try {
					ZD((await YD(e, t)).message || "Sent.", "success"), setTimeout(p, 3500);
				} catch (e) {
					ZD(e.message, "error");
				} finally {
					i.value = !1;
				}
			}
		}
		let h = (e) => m("/api/manage/security/release", { peer: e }), g = (e) => m("/api/manage/security/unban", { ip: e }), _ = () => m(`/api/manage/security/${a.action}`, {
			peer: a.peer,
			seconds: Number(a.seconds),
			reason: a.reason
		}, `${a.action === "quarantine" ? "Quarantine" : "Throttle"} ${a.peer} for ${a.seconds} s? It keeps only SSH and DNS of this server and the protected destinations.`), v;
		return Qi(() => {
			p(), v = setInterval(() => {
				document.hidden || p();
			}, 1e4);
		}), na(() => clearInterval(v)), (e, t) => {
			let m = B("v-btn"), v = B("v-alert"), y = B("v-select"), b = B("v-text-field");
			return H(), U("section", HI, [
				G("div", UI, [t[5] ||= G("h3", null, "Security · alerts and responses", -1), K(m, {
					size: "x-small",
					variant: "text",
					onClick: p
				}, {
					default: R(() => [...t[4] ||= [q("Refresh", -1)]]),
					_: 1
				})]),
				c.value ? (H(), U(V, { key: 1 }, [
					c.value.error ? (H(), W(v, {
						key: 0,
						type: "error",
						variant: "tonal",
						density: "compact",
						class: "mb-2"
					}, {
						default: R(() => [q("security.json was refused, the previous rules stay active: " + M(c.value.error), 1)]),
						_: 1
					})) : J("", !0),
					G("dl", WI, [
						t[7] ||= G("dt", null, "Rules", -1),
						G("dd", GI, M(c.value.version) + " · " + M(c.value.rateLimits) + " rate limits · detection " + M(c.value.detection ? "on" : "off"), 1),
						t[8] ||= G("dt", null, "Automatic response", -1),
						G("dd", null, M(c.value.response.enabled ? `${c.value.response.action} from ${c.value.response.minSeverity} severity, ${c.value.response.seconds} s, at most ${c.value.response.maxPeers} devices` : "off (alerts only)"), 1),
						t[9] ||= G("dt", null, "Alerts since start", -1),
						G("dd", null, [q(M(d.value), 1), c.value.suppressed ? (H(), U("span", KI, " · " + M(c.value.suppressed) + " repeated, not shown", 1)) : J("", !0)]),
						t[10] ||= G("dt", null, "Dropped packets", -1),
						G("dd", null, M(f.value), 1)
					]),
					t[15] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Held devices")], -1),
					c.value.holds.length ? J("", !0) : (H(), U("p", qI, "No device is in quarantine or throttled.")),
					G("dl", JI, [(H(!0), U(V, null, ma(c.value.holds, (e) => (H(), U(V, { key: e.peer }, [G("dt", null, M(e.peer), 1), G("dd", null, [q(M(e.action) + " · " + M(e.reason) + " · by " + M(e.by) + " · " + M(e.secondsLeft) + " s left ", 1), K(m, {
						size: "x-small",
						color: "primary",
						loading: i.value,
						onClick: (t) => h(e.peer)
					}, {
						default: R(() => [...t[11] ||= [q("Release", -1)]]),
						_: 1
					}, 8, ["loading", "onClick"])])], 64))), 128))]),
					c.value.bans.length ? (H(), U(V, { key: 2 }, [t[13] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Banned handshake sources")], -1), G("dl", YI, [(H(!0), U(V, null, ma(c.value.bans, (e) => (H(), U(V, { key: e.ip }, [G("dt", XI, M(e.ip), 1), G("dd", null, [q(M(e.secondsLeft) + " s left ", 1), K(m, {
						size: "x-small",
						loading: i.value,
						onClick: (t) => g(e.ip)
					}, {
						default: R(() => [...t[12] ||= [q("Unban", -1)]]),
						_: 1
					}, 8, ["loading", "onClick"])])], 64))), 128))])], 64)) : J("", !0),
					t[16] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Hold a device by hand")], -1),
					G("div", ZI, [
						K(y, {
							modelValue: a.peer,
							"onUpdate:modelValue": t[0] ||= (e) => a.peer = e,
							items: l.value,
							label: "Device"
						}, null, 8, ["modelValue", "items"]),
						K(y, {
							modelValue: a.action,
							"onUpdate:modelValue": t[1] ||= (e) => a.action = e,
							items: ["quarantine", "throttle"],
							label: "Action"
						}, null, 8, ["modelValue"]),
						K(b, {
							modelValue: a.seconds,
							"onUpdate:modelValue": t[2] ||= (e) => a.seconds = e,
							type: "number",
							min: "30",
							label: "Seconds"
						}, null, 8, ["modelValue"]),
						K(b, {
							modelValue: a.reason,
							"onUpdate:modelValue": t[3] ||= (e) => a.reason = e,
							label: "Reason"
						}, null, 8, ["modelValue"])
					]),
					G("div", QI, [K(m, {
						color: "warning",
						disabled: !a.peer,
						loading: i.value,
						onClick: _
					}, {
						default: R(() => [...t[14] ||= [q("Apply", -1)]]),
						_: 1
					}, 8, ["disabled", "loading"])])
				], 64)) : (H(), W(v, {
					key: 0,
					type: "info",
					variant: "tonal",
					density: "compact"
				}, {
					default: R(() => [...t[6] ||= [q("The VPN server is not running: rules apply when it starts.", -1)]]),
					_: 1
				})),
				t[17] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Latest alerts")], -1),
				r.value ? (H(), U("p", $I, "Your role does not see the full alert history (it names destinations); these are the newest ones of the running server.")) : J("", !0),
				n.value.length ? J("", !0) : (H(), U("p", eL, "No alerts.")),
				(H(!0), U(V, null, ma(n.value, (e) => (H(), U("div", {
					key: e.id,
					class: "v4h-alert-line"
				}, [K(v, {
					type: o[e.severity] || "info",
					variant: "tonal",
					density: "compact"
				}, {
					default: R(() => [
						G("strong", null, M(e.message), 1),
						q(" · " + M(s(e.time)), 1),
						e.action && e.action !== "none" ? (H(), U("span", tL, " · response: " + M(e.action), 1)) : J("", !0),
						G("div", nL, M(u(e)), 1)
					]),
					_: 2
				}, 1032, ["type"])]))), 128)),
				t[18] ||= G("p", { class: "v4h-muted v4h-note" }, "Everything here is applied inside the tunnel: the host network, its firewall and this panel are never touched. A quarantined device still reaches SSH and DNS of this server and the protected destinations of security.json.", -1)
			]);
		};
	}
}, iL = { class: "v4h-panel" }, aL = { class: "v4h-panel-head" }, oL = { class: "v4h-kv" }, sL = { class: "v4h-mono" }, cL = { class: "v4h-actions" }, lL = {
	key: 2,
	class: "v4h-muted"
}, uL = { class: "v4h-kv" }, dL = { class: "v4h-muted" }, fL = {
	key: 0,
	class: "v4h-muted"
}, pL = { key: 1 }, mL = {
	key: 2,
	class: "v4h-muted"
}, hL = { class: "v4h-muted v4h-mono" }, gL = { class: "v4h-actions" }, _L = {
	key: 4,
	class: "v4h-pre"
}, vL = {
	__name: "DnsPanel",
	setup(e) {
		let t = /* @__PURE__ */ N(null), n = /* @__PURE__ */ N(null), r = /* @__PURE__ */ N(!1), i = (e) => e ? (/* @__PURE__ */ new Date(e * 1e3)).toLocaleString() : "never", a = X(() => t.value?.active || null), o = X(() => {
			let e = a.value?.queries || 0;
			return e ? `${Math.round(100 * (a.value.cacheHits || 0) / e)} %` : "—";
		}), s = (e) => a.value?.blocklists?.domains?.[e], c = (e) => a.value?.blocklists?.hits?.[e] || 0, l = (e) => a.value?.blocklists?.errors?.[e];
		async function u() {
			try {
				[t.value, n.value] = await Promise.all([YD("/api/manage/dns"), YD("/api/manage/dns/blocklists")]);
			} catch (e) {
				ZD(e.message, "error");
			}
		}
		async function d(e, t) {
			r.value = !0;
			try {
				ZD((await YD(e, t)).message || "Sent.", "success"), setTimeout(u, 3500);
			} catch (e) {
				ZD(e.message, "error");
			} finally {
				r.value = !1;
			}
		}
		let f = () => d("/api/manage/dns/flush", {}), p = (e) => d("/api/manage/dns/blocklists/update", e ? { id: e } : {}), m;
		return Qi(() => {
			u(), m = setInterval(() => {
				document.hidden || u();
			}, 5e3);
		}), na(() => clearInterval(m)), (e, t) => {
			let d = B("v-btn"), m = B("v-alert");
			return H(), U("section", iL, [
				G("div", aL, [t[2] ||= G("h3", null, "DNS cache and block lists", -1), K(d, {
					size: "x-small",
					variant: "text",
					onClick: u
				}, {
					default: R(() => [...t[1] ||= [q("Refresh", -1)]]),
					_: 1
				})]),
				a.value?.enabled ? (H(), U(V, { key: 1 }, [G("dl", oL, [
					t[4] ||= G("dt", null, "Queries", -1),
					G("dd", null, M(a.value.queries) + " · cache hits " + M(a.value.cacheHits) + " (" + M(o.value) + ") · blocked " + M((a.value.blocklisted || 0) + (a.value.denied || 0)), 1),
					t[5] ||= G("dt", null, "Cache", -1),
					G("dd", null, M(a.value.cached) + " / " + M(a.value.cache?.size) + " answers · TTL " + M(a.value.cache?.minTtl) + "–" + M(a.value.cache?.maxTtl) + " s · negative " + M(a.value.cache?.negativeTtl) + " s", 1),
					t[6] ||= G("dt", null, "Only this resolver", -1),
					G("dd", null, M(a.value.enforced ? "yes: DNS and DNS over TLS to other servers are dropped" : "no (enforce: false)"), 1),
					t[7] ||= G("dt", null, "Upstreams", -1),
					G("dd", sL, M(Object.entries(a.value.upstreams || {}).map(([e, t]) => `${e} ${t.ok}✓ ${t.failed}✗`).join(" · ")), 1)
				]), G("div", cL, [K(d, {
					loading: r.value,
					onClick: f
				}, {
					default: R(() => [...t[8] ||= [q("Flush cache", -1)]]),
					_: 1
				}, 8, ["loading"])])], 64)) : (H(), W(m, {
					key: 0,
					type: "info",
					variant: "tonal",
					density: "compact"
				}, {
					default: R(() => [...t[3] ||= [q("The DNS of the server is off or not running. Turn it on in dns.json (\"enabled\": true).", -1)]]),
					_: 1
				})),
				t[11] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Block lists")], -1),
				n.value?.lists?.length ? J("", !0) : (H(), U("p", lL, "No lists yet. Add them to \"blocklists\" in dns.json (Insert example shows the format), then download them here.")),
				G("dl", uL, [(H(!0), U(V, null, ma(n.value?.lists || [], (e) => (H(), U(V, { key: e.id }, [G("dt", null, [q(M(e.id) + " ", 1), G("span", dL, M(e.category), 1)]), G("dd", null, [
					e.enabled ? J("", !0) : (H(), U("span", fL, "disabled · ")),
					q(" " + M(s(e.id) ?? 0) + " domains loaded · " + M(c(e.id)) + " blocked · stored " + M(e.domains ?? 0) + ", " + M(i(e.updated)) + " ", 1),
					e.alert ? (H(), U("span", pL, " · alert " + M(e.alert), 1)) : J("", !0),
					l(e.id) ? (H(), U("span", mL, " · " + M(l(e.id)), 1)) : J("", !0),
					e.url ? (H(), W(d, {
						key: 3,
						size: "x-small",
						loading: r.value || n.value?.job?.running,
						onClick: (t) => p(e.id)
					}, {
						default: R(() => [...t[9] ||= [q("Download", -1)]]),
						_: 1
					}, 8, ["loading", "onClick"])) : J("", !0),
					G("div", hL, M(e.url || e.file), 1)
				])], 64))), 128))]),
				G("div", gL, [K(d, {
					color: "primary",
					disabled: !n.value?.lists?.some((e) => e.url),
					loading: r.value || n.value?.job?.running,
					onClick: t[0] ||= (e) => p()
				}, {
					default: R(() => [...t[10] ||= [q("Download all", -1)]]),
					_: 1
				}, 8, ["disabled", "loading"])]),
				n.value?.job?.error ? (H(), W(m, {
					key: 3,
					type: "error",
					variant: "tonal",
					density: "compact"
				}, {
					default: R(() => [q(M(n.value.job.error), 1)]),
					_: 1
				})) : n.value?.job?.report ? (H(), U("pre", _L, M(n.value.job.report.lists.map((e) => `${e.id}: ${e.ok ? e.domains + " domains" : e.error}`).join("\n")), 1)) : J("", !0),
				t[12] ||= G("p", { class: "v4h-muted v4h-note" }, "Lists are downloaded over HTTPS by this panel and loaded by the server in the background. A listed domain blocks its subdomains; an \"allow\" rule in dns.json is an exception. Devices that use another resolver skip the lists unless \"enforce\" is true (DNS over HTTPS cannot be stopped by port).", -1)
			]);
		};
	}
}, yL = { class: "v4h-panel-head" }, bL = {
	key: 0,
	class: "v4h-muted v4h-mono"
}, xL = {
	key: 0,
	class: "v4h-muted"
}, SL = { class: "v4h-kv" }, CL = { class: "v4h-mono" }, wL = { class: "v4h-mono v4h-muted" }, TL = { class: "v4h-actions" }, EL = { class: "v4h-actions" }, DL = { class: "v4h-actions" }, OL = { class: "v4h-mono" }, kL = { class: "v4h-actions" }, AL = ["disabled"], jL = { class: "v4h-muted" }, ML = {
	__name: "ModelFiles",
	props: { files: {
		type: Object,
		default: null
	} },
	emits: ["changed", "use"],
	setup(e, { emit: t }) {
		let n = e, r = t, i = [
			{
				title: "Qwen2.5 1.5B Instruct · Q8_0 · ≈1.9 GB",
				value: "https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/resolve/main/qwen2.5-1.5b-instruct-q8_0.gguf"
			},
			{
				title: "Qwen2.5 3B Instruct · Q4_K_M · ≈2.1 GB",
				value: "https://huggingface.co/Qwen/Qwen2.5-3B-Instruct-GGUF/resolve/main/qwen2.5-3b-instruct-q4_k_m.gguf"
			},
			{
				title: "Llama 3.2 3B Instruct · Q4_K_M · ≈2.0 GB",
				value: "https://huggingface.co/bartowski/Llama-3.2-3B-Instruct-GGUF/resolve/main/Llama-3.2-3B-Instruct-Q4_K_M.gguf"
			}
		], a = /* @__PURE__ */ Zt({
			url: "",
			name: "",
			sha256: "",
			use: !0,
			busy: !1
		}), o = /* @__PURE__ */ Zt({
			file: null,
			sent: 0,
			running: !1,
			cancel: !1,
			use: !0
		}), s = X(() => n.files?.download || null), c = X(() => s.value?.state === "running"), l = (e, t) => t ? Math.min(100, Math.round(e * 100 / t)) : 0, u = (e) => e.replace(/[^A-Za-z0-9._-]/g, "_");
		async function d(e, t, n) {
			if (n && !window.confirm(n)) return null;
			try {
				let n = await YD(e, t);
				return ZD(n.message || "Done.", "success"), r("changed"), n;
			} catch (e) {
				return ZD(e.message, "error"), null;
			}
		}
		async function f() {
			a.busy = !0, await d("/api/manage/analyst/download", {
				url: a.url.trim(),
				name: a.name.trim(),
				sha256: a.sha256.trim(),
				use: a.use
			}), a.busy = !1;
		}
		let p = () => d("/api/manage/analyst/download/cancel", {}), m = (e) => d("/api/manage/analyst/models/delete", {
			name: e,
			confirm: "delete"
		}, `Delete ${e} from the server?`), h = (e) => {
			o.file = e.target.files?.[0] || null, o.sent = 0;
		};
		async function g() {
			let e = o.file;
			if (!e) return;
			let t = u(e.name);
			Object.assign(o, {
				running: !0,
				cancel: !1,
				sent: 0
			});
			try {
				let n = 0;
				for (; n < e.size;) {
					if (o.cancel) throw Error("Upload cancelled; send it again to start over.");
					let r = await fetch(`/api/manage/analyst/upload?name=${encodeURIComponent(t)}&offset=${n}&size=${e.size}`, {
						method: "POST",
						headers: { "Content-Type": "application/octet-stream" },
						body: e.slice(n, n + IF)
					}), i = await r.json().catch(() => ({}));
					if (!r.ok) throw Error(i.error || `HTTP ${r.status}`);
					n = i.received, o.sent = n;
				}
				ZD((await YD("/api/manage/analyst/upload/finish", {
					name: t,
					size: e.size,
					use: o.use
				})).message || "Uploaded.", "success"), o.file = null;
			} catch (e) {
				ZD(e.message, "error");
			} finally {
				o.running = !1, r("changed");
			}
		}
		return (t, n) => {
			let d = B("v-chip"), _ = B("v-btn"), v = B("v-select"), y = B("v-text-field"), b = B("v-switch"), x = B("v-progress-linear"), S = B("v-alert");
			return H(), U("div", null, [
				G("div", yL, [n[7] ||= G("h3", null, "Models on the server", -1), e.files ? (H(), U("span", bL, M(e.files.dir) + " · " + M(e.files.freeMb ?? "?") + " MiB free", 1)) : J("", !0)]),
				e.files?.models?.length ? J("", !0) : (H(), U("p", xL, "No model yet: download one or upload a .gguf file.")),
				G("dl", SL, [(H(!0), U(V, null, ma(e.files?.models || [], (e) => (H(), U(V, { key: e.name }, [G("dt", CL, M(e.name), 1), G("dd", null, [
					q(M(F(SF)(e.bytes)) + " ", 1),
					e.inUse ? (H(), W(d, {
						key: 0,
						size: "x-small",
						color: "primary"
					}, {
						default: R(() => [...n[8] ||= [q("in use", -1)]]),
						_: 1
					})) : (H(), W(_, {
						key: 1,
						size: "x-small",
						color: "primary",
						variant: "tonal",
						onClick: (t) => r("use", e.path)
					}, {
						default: R(() => [...n[9] ||= [q("Use", -1)]]),
						_: 1
					}, 8, ["onClick"])),
					e.inUse ? J("", !0) : (H(), W(_, {
						key: 2,
						size: "x-small",
						variant: "text",
						onClick: (t) => m(e.name)
					}, {
						default: R(() => [...n[10] ||= [q("Delete", -1)]]),
						_: 1
					}, 8, ["onClick"]))
				])], 64))), 128)), (H(!0), U(V, null, ma(e.files?.partial || [], (e) => (H(), U(V, { key: e.name + ".part" }, [G("dt", wL, M(e.name) + " (incomplete)", 1), G("dd", null, [q(M(F(SF)(e.bytes)) + " ", 1), K(_, {
					size: "x-small",
					variant: "text",
					disabled: o.running || c.value,
					onClick: (t) => m(e.name)
				}, {
					default: R(() => [...n[11] ||= [q("Delete", -1)]]),
					_: 1
				}, 8, ["disabled", "onClick"])])], 64))), 128))]),
				n[16] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Download (HTTPS)")], -1),
				K(v, {
					modelValue: a.url,
					"onUpdate:modelValue": n[0] ||= (e) => a.url = e,
					items: i,
					label: "Suggested models",
					density: "compact",
					"hide-details": "",
					class: "mb-2"
				}, null, 8, ["modelValue"]),
				K(y, {
					modelValue: a.url,
					"onUpdate:modelValue": n[1] ||= (e) => a.url = e,
					label: "Address of a .gguf file",
					placeholder: "https://huggingface.co/…/resolve/main/model.gguf",
					density: "compact",
					class: "v4h-mono"
				}, null, 8, ["modelValue"]),
				G("div", TL, [K(y, {
					modelValue: a.name,
					"onUpdate:modelValue": n[2] ||= (e) => a.name = e,
					label: "File name (optional)",
					density: "compact",
					style: { "max-width": "260px" }
				}, null, 8, ["modelValue"]), K(y, {
					modelValue: a.sha256,
					"onUpdate:modelValue": n[3] ||= (e) => a.sha256 = e,
					label: "SHA-256 (optional, checked at the end)",
					density: "compact",
					class: "v4h-mono"
				}, null, 8, ["modelValue"])]),
				G("div", EL, [K(b, {
					modelValue: a.use,
					"onUpdate:modelValue": n[4] ||= (e) => a.use = e,
					label: "Use when done",
					density: "compact",
					"hide-details": "",
					color: "primary"
				}, null, 8, ["modelValue"]), K(_, {
					color: "primary",
					loading: a.busy,
					disabled: c.value || !a.url.trim(),
					onClick: f
				}, {
					default: R(() => [...n[12] ||= [q("Download", -1)]]),
					_: 1
				}, 8, ["loading", "disabled"])]),
				s.value ? (H(), U(V, { key: 1 }, [
					G("div", DL, [G("span", OL, M(s.value.name) + " · " + M(s.value.state) + " · " + M(F(SF)(s.value.bytes)) + M(s.value.total ? ` of ${F(SF)(s.value.total)}` : ""), 1), c.value ? (H(), W(_, {
						key: 0,
						size: "x-small",
						variant: "text",
						onClick: p
					}, {
						default: R(() => [...n[13] ||= [q("Cancel", -1)]]),
						_: 1
					})) : J("", !0)]),
					c.value ? (H(), W(x, {
						key: 0,
						"model-value": l(s.value.bytes, s.value.total),
						indeterminate: !s.value.total,
						color: "primary",
						class: "mb-2"
					}, null, 8, ["model-value", "indeterminate"])) : J("", !0),
					s.value.error ? (H(), W(S, {
						key: 1,
						type: "error",
						variant: "tonal",
						density: "compact"
					}, {
						default: R(() => [q(M(s.value.error), 1)]),
						_: 1
					})) : J("", !0)
				], 64)) : J("", !0),
				n[17] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Upload from this computer")], -1),
				G("div", kL, [
					G("input", {
						type: "file",
						accept: ".gguf",
						disabled: o.running,
						onChange: h
					}, null, 40, AL),
					K(b, {
						modelValue: o.use,
						"onUpdate:modelValue": n[5] ||= (e) => o.use = e,
						label: "Use when done",
						density: "compact",
						"hide-details": "",
						color: "primary"
					}, null, 8, ["modelValue"]),
					K(_, {
						color: "primary",
						loading: o.running,
						disabled: !o.file,
						onClick: g
					}, {
						default: R(() => [...n[14] ||= [q("Upload", -1)]]),
						_: 1
					}, 8, ["loading", "disabled"]),
					o.running ? (H(), W(_, {
						key: 0,
						size: "x-small",
						variant: "text",
						onClick: n[6] ||= (e) => o.cancel = !0
					}, {
						default: R(() => [...n[15] ||= [q("Cancel", -1)]]),
						_: 1
					})) : J("", !0)
				]),
				o.file ? (H(), U(V, { key: 2 }, [G("span", jL, M(u(o.file.name)) + " · " + M(F(SF)(o.sent)) + " of " + M(F(SF)(o.file.size)), 1), K(x, {
					"model-value": l(o.sent, o.file.size),
					color: "primary",
					class: "mb-2"
				}, null, 8, ["model-value"])], 64)) : J("", !0)
			]);
		};
	}
}, NL = { class: "v4h-panel" }, PL = { class: "v4h-panel-head" }, FL = { class: "v4h-kv" }, IL = { key: 0 }, LL = {
	key: 1,
	style: { color: "rgb(var(--v-theme-error))" }
}, RL = { class: "v4h-actions" }, zL = { class: "v4h-actions" }, BL = { class: "v4h-actions" }, VL = { class: "v4h-actions" }, HL = { class: "v4h-panel-head" }, UL = { class: "v4h-muted" }, WL = { key: 0 }, GL = { key: 0 }, KL = { class: "v4h-mono" }, qL = {
	key: 0,
	class: "v4h-muted"
}, JL = { key: 0 }, YL = {
	key: 1,
	class: "v4h-kv"
}, XL = { class: "v4h-kv" }, ZL = { class: "v4h-kv" }, QL = {
	__name: "AnalystPanel",
	setup(e) {
		let t = /* @__PURE__ */ N(null), n = /* @__PURE__ */ N(!1), r = /* @__PURE__ */ N(null), i = /* @__PURE__ */ N([]), a = /* @__PURE__ */ N(!1), o = /* @__PURE__ */ Zt({
			model: "",
			fast: !0,
			max_context: 4096,
			max_tokens: 384,
			autoload: !1
		}), s = /* @__PURE__ */ Zt({
			task: "search",
			question: "",
			minutes: 15,
			alert: ""
		}), c = [{
			value: "search",
			title: "Question → search"
		}, {
			value: "ask",
			title: "Question about the last minutes"
		}], l = {
			high: "error",
			medium: "warning",
			low: "info",
			info: void 0
		}, u = X(() => t.value?.status || {}), d = X(() => r.value?.result || null), f = X(() => r.value && ["queued", "running"].includes(r.value.state)), p = X(() => {
			let e = u.value;
			return e.configured ? e.loading ? "loading…" : e.loaded ? `loaded: ${e.loaded}${e.running ? " · thinking" : ""}${e.queued ? ` · ${e.queued} queued` : ""}` : e.exists ? `not loaded (${e.sizeMb} MiB, opens at the first question)` : "file not found" : "no model chosen";
		});
		async function m() {
			try {
				t.value = await YD("/api/manage/analyst"), Object.assign(o, {
					fast: !0,
					max_context: 4096,
					max_tokens: 384,
					autoload: !1,
					model: ""
				}, t.value.document || {});
			} catch (e) {
				ZD(e.message, "error");
			}
			try {
				i.value = (await YD("/api/manage/alerts?limit=20")).alerts, a.value = !1;
			} catch {
				a.value = !0;
			}
		}
		async function h() {
			try {
				let e = await YD("/api/manage/analyst");
				t.value = {
					...t.value,
					status: e.status,
					files: e.files
				};
			} catch {}
		}
		async function g(e, r) {
			n.value = !0;
			try {
				let n = await YD(e, r);
				return ZD(n.message || "Sent.", "success"), n.status && (t.value = {
					...t.value,
					status: n.status
				}), n;
			} catch (e) {
				return ZD(e.message, "error"), null;
			} finally {
				n.value = !1;
			}
		}
		let _ = (e) => {
			o.model = e, v();
		}, v = () => g("/api/manage/analyst", { document: {
			model: o.model.trim(),
			fast: !!o.fast,
			max_context: Number(o.max_context),
			max_tokens: Number(o.max_tokens),
			autoload: !!o.autoload
		} });
		async function y(e) {
			let t = await g("/api/manage/analyst/ask", e);
			t?.job && (r.value = t.job, T());
		}
		let b = () => y({
			task: s.task,
			question: s.question,
			minutes: Number(s.minutes)
		}), x = () => y({
			task: "triage",
			minutes: Number(s.minutes)
		}), S = (e) => y({
			task: "explain",
			alert: e
		}), C = (e) => e?.query !== void 0 && nO(e.source || "packets", e.query), w;
		function T() {
			clearTimeout(w), w = setTimeout(async () => {
				if (r.value) {
					try {
						r.value = await YD(`/api/manage/analyst/jobs/${r.value.id}`);
					} catch (e) {
						ZD(e.message, "error");
						return;
					}
					f.value ? T() : h();
				}
			}, 1500);
		}
		let E, D = 0;
		return Qi(() => {
			m(), E = setInterval(() => {
				D += 1;
				let e = t.value?.files?.download?.state === "running";
				!document.hidden && (e || D % 3 == 0) && h();
			}, 1500);
		}), na(() => {
			clearInterval(E), clearTimeout(w);
		}), (e, y) => {
			let w = B("v-btn"), T = B("v-text-field"), E = B("v-switch"), D = B("v-select"), ee = B("v-alert"), te = B("v-progress-linear"), ne = B("v-chip");
			return H(), U("section", NL, [
				G("div", PL, [y[11] ||= G("h3", null, "Analyst · local model", -1), K(w, {
					size: "x-small",
					variant: "text",
					onClick: m
				}, {
					default: R(() => [...y[10] ||= [q("Refresh", -1)]]),
					_: 1
				})]),
				y[24] ||= G("p", { class: "v4h-muted" }, "A GGUF model on this computer helps to read the traffic: questions become searches, alerts are ranked and explained. It runs at low priority in the panel, reads totals, names and alerts (never payloads) and only suggests: nothing is applied.", -1),
				G("dl", FL, [
					y[12] ||= G("dt", null, "Model", -1),
					G("dd", null, M(p.value), 1),
					u.value.error ? (H(), U("dt", IL, "Error")) : J("", !0),
					u.value.error ? (H(), U("dd", LL, M(u.value.error), 1)) : J("", !0)
				]),
				K(T, {
					modelValue: o.model,
					"onUpdate:modelValue": y[0] ||= (e) => o.model = e,
					label: "GGUF file (absolute path)",
					placeholder: "/var/lib/vpn4hound/models/model.gguf",
					density: "compact",
					class: "v4h-mono"
				}, null, 8, ["modelValue"]),
				G("div", RL, [
					K(T, {
						modelValue: o.max_context,
						"onUpdate:modelValue": y[1] ||= (e) => o.max_context = e,
						label: "Context tokens",
						type: "number",
						density: "compact",
						style: { "max-width": "150px" }
					}, null, 8, ["modelValue"]),
					K(T, {
						modelValue: o.max_tokens,
						"onUpdate:modelValue": y[2] ||= (e) => o.max_tokens = e,
						label: "Answer tokens",
						type: "number",
						density: "compact",
						style: { "max-width": "150px" }
					}, null, 8, ["modelValue"]),
					K(E, {
						modelValue: o.fast,
						"onUpdate:modelValue": y[3] ||= (e) => o.fast = e,
						label: "Fast int8",
						density: "compact",
						"hide-details": "",
						color: "primary"
					}, null, 8, ["modelValue"]),
					K(E, {
						modelValue: o.autoload,
						"onUpdate:modelValue": y[4] ||= (e) => o.autoload = e,
						label: "Load at start",
						density: "compact",
						"hide-details": "",
						color: "primary"
					}, null, 8, ["modelValue"])
				]),
				G("div", zL, [
					K(w, {
						loading: n.value,
						onClick: v
					}, {
						default: R(() => [...y[13] ||= [q("Save", -1)]]),
						_: 1
					}, 8, ["loading"]),
					K(w, {
						loading: n.value,
						disabled: !u.value.configured || u.value.loading,
						onClick: y[5] ||= (e) => g("/api/manage/analyst/load", {})
					}, {
						default: R(() => [...y[14] ||= [q("Load", -1)]]),
						_: 1
					}, 8, ["loading", "disabled"]),
					K(w, {
						variant: "text",
						loading: n.value,
						disabled: !u.value.loaded,
						onClick: y[6] ||= (e) => g("/api/manage/analyst/unload", {})
					}, {
						default: R(() => [...y[15] ||= [q("Unload", -1)]]),
						_: 1
					}, 8, ["loading", "disabled"])
				]),
				K(ML, {
					files: t.value?.files,
					onChanged: h,
					onUse: _
				}, null, 8, ["files"]),
				y[25] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Ask")], -1),
				G("div", BL, [K(D, {
					modelValue: s.task,
					"onUpdate:modelValue": y[7] ||= (e) => s.task = e,
					items: c,
					label: "Task",
					density: "compact",
					style: { "max-width": "260px" },
					"hide-details": ""
				}, null, 8, ["modelValue"]), K(T, {
					modelValue: s.minutes,
					"onUpdate:modelValue": y[8] ||= (e) => s.minutes = e,
					label: "Minutes",
					type: "number",
					density: "compact",
					style: { "max-width": "110px" },
					"hide-details": ""
				}, null, 8, ["modelValue"])]),
				K(T, {
					modelValue: s.question,
					"onUpdate:modelValue": y[9] ||= (e) => s.question = e,
					label: "Question",
					placeholder: "DNS of the phone to unknown names in the last hour",
					density: "compact",
					counter: "500",
					onKeyup: pu(b, ["enter"])
				}, null, 8, ["modelValue"]),
				G("div", VL, [K(w, {
					color: "primary",
					loading: n.value || f.value,
					disabled: !u.value.configured || !s.question.trim(),
					onClick: b
				}, {
					default: R(() => [...y[16] ||= [q("Ask", -1)]]),
					_: 1
				}, 8, ["loading", "disabled"]), K(w, {
					loading: n.value || f.value,
					disabled: !u.value.configured,
					onClick: x
				}, {
					default: R(() => [q("Triage the last " + M(s.minutes) + " min", 1)]),
					_: 1
				}, 8, ["loading", "disabled"])]),
				u.value.configured ? J("", !0) : (H(), W(ee, {
					key: 0,
					type: "info",
					variant: "tonal",
					density: "compact"
				}, {
					default: R(() => [...y[17] ||= [q("Choose a .gguf file first, such as a small instruct model (Qwen 2.5 1.5B, Llama 3.2 3B, Phi-3 mini).", -1)]]),
					_: 1
				})),
				r.value ? (H(), U(V, { key: 1 }, [
					G("div", HL, [y[18] ||= G("h3", null, "Answer", -1), G("span", UL, [q(M(r.value.state), 1), d.value ? (H(), U("span", WL, " · " + M(d.value.model) + " · " + M(d.value.seconds) + " s", 1)) : J("", !0)])]),
					f.value ? (H(), W(te, {
						key: 0,
						indeterminate: "",
						color: "primary",
						class: "mb-2"
					})) : J("", !0),
					r.value.state === "failed" ? (H(), W(ee, {
						key: 1,
						type: "error",
						variant: "tonal",
						density: "compact"
					}, {
						default: R(() => [q(M(r.value.error), 1)]),
						_: 1
					})) : J("", !0),
					d.value ? (H(), U(V, { key: 2 }, [
						d.value.why || d.value.answer || d.value.summary || d.value.explanation ? (H(), U("p", GL, M(d.value.why || d.value.answer || d.value.summary || d.value.explanation), 1)) : J("", !0),
						(H(!0), U(V, null, ma([d.value.query === void 0 ? d.value.search : d.value].filter((e) => e && e.query), (e) => (H(), U("div", {
							key: e.query,
							class: "v4h-actions"
						}, [
							G("code", KL, M(e.query), 1),
							K(w, {
								size: "x-small",
								color: "primary",
								variant: "tonal",
								onClick: (t) => C(e)
							}, {
								default: R(() => [...y[19] ||= [q("Open in Traffic", -1)]]),
								_: 1
							}, 8, ["onClick"]),
							e.dropped?.length ? (H(), U("span", qL, "dropped: " + M(e.dropped.join(" ")), 1)) : J("", !0)
						]))), 128)),
						(H(), U(V, null, ma([
							"benign",
							"risky",
							"check",
							"next"
						], (e) => (H(), U(V, { key: e }, [d.value[e]?.length ? (H(), U("ul", JL, [(H(!0), U(V, null, ma(d.value[e], (t) => (H(), U("li", { key: t }, [G("b", null, M(e) + ":", 1), q(" " + M(t), 1)]))), 128))])) : J("", !0)], 64))), 64)),
						d.value.findings?.length ? (H(), U("dl", YL, [(H(!0), U(V, null, ma(d.value.findings, (e, t) => (H(), U(V, { key: t }, [G("dt", null, [K(ne, {
							size: "x-small",
							color: l[e.severity]
						}, {
							default: R(() => [q(M(e.severity), 1)]),
							_: 2
						}, 1032, ["color"]), q(" " + M(e.device), 1)]), G("dd", null, [
							G("b", null, M(e.title), 1),
							q(" · " + M(e.why) + " ", 1),
							e.search?.query ? (H(), W(w, {
								key: 0,
								size: "x-small",
								variant: "text",
								onClick: (t) => C(e.search)
							}, {
								default: R(() => [q(M(e.search.query), 1)]),
								_: 2
							}, 1032, ["onClick"])) : J("", !0)
						])], 64))), 128))])) : J("", !0),
						d.value.leads?.length ? (H(), U(V, { key: 2 }, [y[21] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "From the alerts")], -1), G("dl", XL, [(H(!0), U(V, null, ma(d.value.leads, (e) => (H(), U(V, { key: e.alert }, [G("dt", null, [K(ne, {
							size: "x-small",
							color: l[e.severity]
						}, {
							default: R(() => [q(M(e.severity), 1)]),
							_: 2
						}, 1032, ["color"])]), G("dd", null, [
							q(M(e.title) + " ", 1),
							K(w, {
								size: "x-small",
								variant: "text",
								onClick: (t) => C(e.search)
							}, {
								default: R(() => [q(M(e.search.query), 1)]),
								_: 2
							}, 1032, ["onClick"]),
							K(w, {
								size: "x-small",
								variant: "text",
								onClick: (t) => S(e.alert)
							}, {
								default: R(() => [...y[20] ||= [q("Explain", -1)]]),
								_: 1
							}, 8, ["onClick"])
						])], 64))), 128))])], 64)) : J("", !0)
					], 64)) : J("", !0)
				], 64)) : J("", !0),
				!a.value && i.value.length ? (H(), U(V, { key: 2 }, [y[23] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Explain an alert")], -1), G("dl", ZL, [(H(!0), U(V, null, ma(i.value.slice(0, 8), (e) => (H(), U(V, { key: e.id }, [G("dt", null, [K(ne, {
					size: "x-small",
					color: l[e.severity]
				}, {
					default: R(() => [q(M(e.severity), 1)]),
					_: 2
				}, 1032, ["color"])]), G("dd", null, [q(M(e.message) + " ", 1), K(w, {
					size: "x-small",
					variant: "text",
					disabled: !u.value.configured,
					onClick: (t) => S(e.id)
				}, {
					default: R(() => [...y[22] ||= [q("Explain", -1)]]),
					_: 1
				}, 8, ["disabled", "onClick"])])], 64))), 128))])], 64)) : J("", !0)
			]);
		};
	}
}, $L = { class: "v4h-panel" }, eR = { class: "v4h-panel-head" }, tR = {
	key: 1,
	class: "v4h-kv"
}, nR = { class: "v4h-mono" }, rR = { class: "v4h-mono" }, iR = {
	key: 2,
	class: "v4h-kv"
}, aR = { key: 0 }, oR = { class: "v4h-mono" }, sR = { class: "v4h-muted v4h-mono" }, cR = {
	key: 1,
	class: "v4h-muted"
}, lR = { class: "v4h-actions" }, uR = {
	key: 4,
	class: "v4h-muted"
}, dR = {
	key: 5,
	class: "v4h-kv"
}, fR = { class: "v4h-mono" }, pR = { class: "v4h-mono" }, mR = { class: "v4h-panel-head" }, hR = {
	key: 6,
	class: "v4h-muted"
}, gR = {
	key: 7,
	class: "v4h-muted"
}, _R = {
	key: 8,
	class: "v4h-kv"
}, vR = { class: "v4h-mono" }, yR = { class: "v4h-muted v4h-note" }, bR = {
	__name: "PrivatePanel",
	setup(e) {
		let t = /* @__PURE__ */ N(null), n = X(() => cO.state?.tunnelPanel || null), r = X(() => t.value?.active || null), i = X(() => r.value?.catalog || null), a = (e) => (e || []).join(", ") || "—", o = X(() => (n.value?.peers || []).map((e) => `${e.name} (${e.role})`).join(", "));
		async function s() {
			try {
				t.value = await YD("/api/manage/dns");
			} catch (e) {
				ZD(e.message, "error");
			}
		}
		let c;
		return Qi(() => {
			s(), c = setInterval(() => {
				document.hidden || s();
			}, 1e4);
		}), na(() => clearInterval(c)), (e, t) => {
			let s = B("v-chip"), c = B("v-alert"), l = B("v-switch"), u = B("v-btn");
			return H(), U("section", $L, [
				G("div", eR, [t[1] ||= G("h3", null, "Panel in the tunnel", -1), K(s, {
					size: "x-small",
					variant: "tonal",
					color: n.value?.listening ? "success" : void 0
				}, {
					default: R(() => [q(M(n.value?.listening ? "Listening" : "Off"), 1)]),
					_: 1
				}, 8, ["color"])]),
				n.value && !n.value.listening ? (H(), W(c, {
					key: 0,
					type: "info",
					variant: "tonal",
					density: "compact"
				}, {
					default: R(() => [q(M(n.value.reason || "Starts with the listener when tunnel_panel is on in the panel settings."), 1)]),
					_: 1
				})) : J("", !0),
				n.value?.listening ? (H(), U("dl", tR, [
					t[2] ||= G("dt", null, "Address", -1),
					G("dd", nR, M(n.value.url) + " · " + M(a(n.value.addresses)), 1),
					t[3] ||= G("dt", null, "Protocols", -1),
					G("dd", null, M(a(n.value.protocols)) + " · port " + M(n.value.port) + "; TCP 80 leads there", 1),
					t[4] ||= G("dt", null, "Key exchange", -1),
					G("dd", rR, M(a(n.value.keyExchange)), 1),
					t[5] ||= G("dt", null, "Certificate", -1),
					G("dd", null, "until " + M(n.value.certificateNotAfter || "—") + " (renewed by itself)", 1),
					t[6] ||= G("dt", null, "Signed in by address", -1),
					G("dd", null, M(o.value || "nobody: give a peer a panel role in Peers"), 1)
				])) : J("", !0),
				n.value?.ca ? (H(), U("dl", iR, [t[7] ||= G("dt", null, "Private CA", -1), n.value.ca.exists ? (H(), U("dd", aR, [
					G("span", oR, M(n.value.ca.subject), 1),
					q(" · until " + M(n.value.ca.notAfter) + " ", 1),
					G("div", sR, "SHA-256 " + M(n.value.ca.fingerprintSha256), 1)
				])) : (H(), U("dd", cR, "Created the first time the panel listens in the tunnel."))])) : J("", !0),
				n.value?.listening ? (H(), W(l, {
					key: 3,
					"model-value": !!n.value.http2,
					label: "Also accept HTTP/2, for browsers without HTTP/3 (Chrome)",
					color: "primary",
					density: "compact",
					inset: "",
					"hide-details": "",
					"onUpdate:modelValue": t[0] ||= (e) => F(hO)("/api/manage/web", { tunnel_http2: e })
				}, null, 8, ["model-value"])) : J("", !0),
				G("div", lR, [n.value?.ca?.exists ? (H(), W(u, {
					key: 0,
					size: "small",
					href: "/panel-ca.pem",
					download: "vpn4hound-panel-ca.pem"
				}, {
					default: R(() => [...t[8] ||= [q("Download panel CA", -1)]]),
					_: 1
				})) : J("", !0)]),
				t[15] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Private DNS")], -1),
				r.value?.enabled ? (H(), U("dl", dR, [
					t[9] ||= G("dt", null, "Panel record", -1),
					G("dd", fR, M(r.value.panel || "off (\"panel\": \"\")") + " → " + M(a(n.value?.addresses)) + " (A, AAAA, HTTPS h3)", 1),
					t[10] ||= G("dt", null, "Local zones", -1),
					G("dd", pR, M(a(r.value.zones)), 1),
					t[11] ||= G("dt", null, "Records", -1),
					G("dd", null, M(r.value.records) + " · " + M(r.value.rules) + " block and allow rules", 1)
				])) : (H(), U("p", uR, "The DNS of the server is off or the server is stopped: devices will not find " + M(n.value?.name || "vpn.internal") + ". It is on unless dns.json has \"enabled\": false.", 1)),
				G("div", mR, [t[12] ||= G("h3", null, "Private network catalog", -1), K(s, {
					size: "x-small",
					variant: "tonal"
				}, {
					default: R(() => [q(M(i.value?.enabled ? `${i.value.services.length} services` : "off"), 1)]),
					_: 1
				})]),
				i.value?.enabled ? i.value.services.length ? (H(), U("dl", _R, [(H(!0), U(V, null, ma(i.value.services, (e) => (H(), U(V, { key: e.instance + e.type }, [G("dt", null, M(e.instance), 1), G("dd", vR, M(e.type) + " · " + M(e.host) + ":" + M(e.port) + " · " + M(a(e.addresses)), 1)], 64))), 128))])) : (H(), U("p", gR, "Nothing found yet; the network is browsed every 2 minutes.")) : (H(), U("p", hR, "Set \"catalog\": true in dns.json to publish what mDNS finds on the network of the server (printers, storage, TVs) as DNS-SD under " + M(i.value?.domain || "home.arpa") + ".", 1)),
				G("p", yR, [
					q("Devices connected with the CLI resolve " + M(n.value?.name || "vpn.internal") + " through the server and trust its CA after ", 1),
					t[13] ||= G("span", { class: "v4h-mono" }, "vpn4hound-cli --trust-panel", -1),
					t[14] ||= q(". Only addresses of the VPN reach the panel there; peers without a role still sign in with a code.", -1)
				])
			]);
		};
	}
}, xR = { class: "v4h-panel" }, SR = { class: "v4h-panel-head" }, CR = { class: "v4h-kv" }, wR = { key: 0 }, TR = { class: "v4h-muted v4h-mono" }, ER = {
	key: 0,
	class: "v4h-muted"
}, DR = { key: 1 }, OR = { class: "v4h-actions" }, kR = {
	key: 1,
	class: "v4h-note"
}, AR = { class: "v4h-kv" }, jR = { class: "v4h-muted" }, MR = {
	__name: "SnifferPanel",
	setup(e) {
		let t = /* @__PURE__ */ N(null), n = /* @__PURE__ */ N(!1), r = /* @__PURE__ */ Zt({
			decoders: !0,
			signatures: !0,
			honeypot: !1,
			tcp: "",
			udp: ""
		}), i = X(() => t.value?.active || null), a = X(() => i.value?.honeypotStatus || null), o = (e) => e.split(/[\s,]+/).filter(Boolean).map(Number);
		function s(e) {
			e && Object.assign(r, {
				decoders: e.decoders,
				signatures: e.signatures,
				honeypot: e.honeypot.enabled,
				tcp: e.honeypot.tcp.join(", "),
				udp: e.honeypot.udp.join(", ")
			});
		}
		async function c(e = !1) {
			try {
				t.value = await YD("/api/manage/sniffer"), e && s(t.value.settings);
			} catch (e) {
				ZD(e.message, "error");
			}
		}
		async function l() {
			n.value = !0;
			let e = {
				...t.value?.document || {},
				decoders: r.decoders,
				signatures: r.signatures,
				honeypot: {
					enabled: r.honeypot,
					tcp: o(r.tcp),
					udp: o(r.udp)
				}
			};
			try {
				ZD((await YD("/api/manage/sniffer", { document: e })).message, "success"), setTimeout(() => c(!0), 3500);
			} catch (e) {
				ZD(e.message, "error");
			} finally {
				n.value = !1;
			}
		}
		let u;
		return Qi(() => {
			c(!0), u = setInterval(() => {
				document.hidden || c();
			}, 5e3);
		}), na(() => clearInterval(u)), (e, o) => {
			let s = B("v-btn"), u = B("v-alert"), d = B("v-switch"), f = B("v-text-field");
			return H(), U("section", xR, [
				G("div", SR, [o[7] ||= G("h3", null, "Sniffer and honeypot", -1), K(s, {
					size: "x-small",
					variant: "text",
					onClick: o[0] ||= (e) => c(!0)
				}, {
					default: R(() => [...o[6] ||= [q("Refresh", -1)]]),
					_: 1
				})]),
				i.value?.error ? (H(), W(u, {
					key: 0,
					type: "error",
					variant: "tonal",
					density: "compact"
				}, {
					default: R(() => [q(M(i.value.error), 1)]),
					_: 1
				})) : J("", !0),
				G("dl", CR, [
					o[8] ||= G("dt", null, "Decoders", -1),
					G("dd", null, M(i.value ? i.value.decoders ? "on: SSH, SMB, SIP, QUIC, Kerberos, MQTT and 25 more named in the packet list" : "off" : "starts with the listener"), 1),
					o[9] ||= G("dt", null, "Signatures", -1),
					G("dd", null, M(i.value ? i.value.signatures ? `${i.value.signatureCount} attack strings (${i.value.extraSignatures} of yours)` : "off" : "—"), 1),
					o[10] ||= G("dt", null, "Honeypot", -1),
					a.value?.running ? (H(), U("dd", wR, [
						q(M(a.value.listening.length) + " decoys · " + M(a.value.sessions) + " probes · " + M(a.value.refused) + " refused ", 1),
						G("div", TR, M(a.value.listening.join(" · ")), 1),
						a.value.errors.length ? (H(), U("div", ER, M(a.value.errors.join(" · ")), 1)) : J("", !0)
					])) : (H(), U("dd", DR, "off"))
				]),
				G("form", {
					class: "v4h-fields v4h-subform",
					onSubmit: du(l, ["prevent"])
				}, [
					K(d, {
						modelValue: r.decoders,
						"onUpdate:modelValue": o[1] ||= (e) => r.decoders = e,
						label: "Name application protocols in the copy of the traffic",
						density: "compact",
						"hide-details": "",
						color: "primary"
					}, null, 8, ["modelValue"]),
					K(d, {
						modelValue: r.signatures,
						"onUpdate:modelValue": o[2] ||= (e) => r.signatures = e,
						label: "Look for attack strings sent by devices",
						density: "compact",
						"hide-details": "",
						color: "primary"
					}, null, 8, ["modelValue"]),
					K(d, {
						modelValue: r.honeypot,
						"onUpdate:modelValue": o[3] ||= (e) => r.honeypot = e,
						label: "Decoys on the address of the server in the tunnel",
						density: "compact",
						"hide-details": "",
						color: "primary"
					}, null, 8, ["modelValue"]),
					K(f, {
						modelValue: r.tcp,
						"onUpdate:modelValue": o[4] ||= (e) => r.tcp = e,
						label: "Decoy TCP ports",
						disabled: !r.honeypot,
						hint: "Not 53 or 443: the server serves them",
						"persistent-hint": ""
					}, null, 8, ["modelValue", "disabled"]),
					K(f, {
						modelValue: r.udp,
						"onUpdate:modelValue": o[5] ||= (e) => r.udp = e,
						label: "Decoy UDP ports",
						disabled: !r.honeypot
					}, null, 8, ["modelValue", "disabled"]),
					G("div", OR, [K(s, {
						color: "primary",
						type: "submit",
						loading: n.value
					}, {
						default: R(() => [...o[11] ||= [q("Save", -1)]]),
						_: 1
					}, 8, ["loading"])])
				], 32),
				t.value?.signatures?.length ? (H(), U("details", kR, [o[12] ||= G("summary", null, "Built-in signatures", -1), G("dl", AR, [(H(!0), U(V, null, ma(t.value.signatures, (e) => (H(), U(V, { key: e.name }, [G("dt", null, M(e.name), 1), G("dd", jR, M(e.category) + " · " + M(e.severity), 1)], 64))), 128))])])) : J("", !0),
				o[13] ||= G("p", { class: "v4h-muted v4h-note" }, "Each finding is an alert of the device (kinds \"signature\" and \"honeypot\") with what it sent, and follows the responses of security.json. No device has a reason to open a decoy: whoever does is probing the server. Signatures of your own go in \"extra_signatures\" of sniffer.json.", -1)
			]);
		};
	}
}, NR = { class: "v4h-panel" }, PR = { class: "v4h-panel-head" }, FR = { class: "v4h-mono" }, IR = { class: "v4h-muted" }, LR = { class: "v4h-actions" }, RR = { class: "v4h-muted v4h-note" }, zR = {
	key: 1,
	class: "v4h-muted"
}, BR = {
	__name: "InterfaceChoice",
	props: { service: String },
	setup(e) {
		let t = e, n = {
			panel: {
				title: "Interfaces of this panel",
				path: "/api/manage/web",
				field: "interfaces",
				note: "Other devices open the panel by its name inside the VPN. Only a panel started with --host 0.0.0.0 also answers these networks, over plain HTTP."
			},
			proxy: {
				title: "Interfaces of the browser proxy",
				path: "/api/manage/web",
				field: "proxy_interfaces",
				note: "No password: anyone on a chosen network may browse through it, and what they browse is captured here. Other computers cannot reach this one through it, nor use its cache."
			},
			vpn: {
				title: "Interfaces of the VPN listener",
				path: "/api/manage/server",
				field: "interfaces",
				note: "Datagrams from other interfaces are dropped without an answer (counter interfaceRefused). A running listener applies it within 3 s."
			}
		}, r = X(() => n[t.service]), i = X(() => cO.state?.access?.[t.service]), a = /* @__PURE__ */ N(!0), o = /* @__PURE__ */ N([]), s = /* @__PURE__ */ N(!1), c = X(() => i.value ? JSON.stringify(i.value.choice) : ""), l = X(() => a.value ? "all" : o.value), u = X(() => !!i.value && JSON.stringify(l.value) !== c.value), d = (e) => i.value.port ? `${e}:${i.value.port}` : e;
		function f() {
			i.value && (a.value = i.value.choice === "all", o.value = a.value ? i.value.interfaces.filter((e) => !e.missing).map((e) => e.name) : [...i.value.choice]);
		}
		z(c, (e, t) => {
			u.value && JSON.stringify(l.value) !== t || f();
		}, { immediate: !0 });
		async function p() {
			s.value = !0, await hO(r.value.path, { [r.value.field]: l.value }) && f(), s.value = !1;
		}
		return (e, t) => {
			let n = B("v-chip"), c = B("v-alert"), l = B("v-switch"), m = B("v-checkbox"), h = B("v-btn");
			return H(), U("section", NR, [G("div", PR, [G("h3", null, M(r.value.title), 1), u.value ? (H(), W(n, {
				key: 0,
				size: "x-small",
				color: "warning",
				variant: "tonal"
			}, {
				default: R(() => [...t[2] ||= [q("unsaved", -1)]]),
				_: 1
			})) : J("", !0)]), i.value ? (H(), U(V, { key: 0 }, [
				i.value.everywhere ? J("", !0) : (H(), W(c, {
					key: 0,
					type: "info",
					variant: "tonal",
					density: "compact",
					class: "mb-3"
				}, {
					default: R(() => [q("It listens on " + M(i.value.host || "—") + " only: this choice counts when it listens on every address (0.0.0.0).", 1)]),
					_: 1
				})),
				K(l, {
					modelValue: a.value,
					"onUpdate:modelValue": t[0] ||= (e) => a.value = e,
					label: "Every interface, now and future ones",
					color: "primary",
					inset: "",
					"hide-details": ""
				}, null, 8, ["modelValue"]),
				(H(!0), U(V, null, ma(i.value.interfaces, (e) => (H(), W(m, {
					key: e.name,
					modelValue: o.value,
					"onUpdate:modelValue": t[1] ||= (e) => o.value = e,
					value: e.name,
					disabled: a.value,
					density: "compact",
					"hide-details": ""
				}, {
					label: R(() => [G("span", FR, M(e.name), 1), G("span", IR, "\xA0· " + M(e.missing ? "not present now" : e.addresses.map(d).join(", ")), 1)]),
					_: 2
				}, 1032, [
					"modelValue",
					"value",
					"disabled"
				]))), 128)),
				G("div", LR, [K(h, {
					color: "primary",
					loading: s.value,
					disabled: !u.value,
					onClick: p
				}, {
					default: R(() => [...t[3] ||= [q("Save", -1)]]),
					_: 1
				}, 8, ["loading", "disabled"]), K(h, {
					variant: "text",
					disabled: !u.value,
					onClick: f
				}, {
					default: R(() => [...t[4] ||= [q("Revert", -1)]]),
					_: 1
				}, 8, ["disabled"])]),
				G("p", RR, "Applies at once. This computer always gets in. " + M(r.value.note), 1)
			], 64)) : (H(), U("p", zR, "Loading…"))]);
		};
	}
}, VR = { class: "v4h-drawer" }, HR = { class: "v4h-drawer-head" }, UR = { class: "v4h-badge" }, WR = { class: "v4h-grow" }, GR = { class: "v4h-muted" }, KR = { class: "v4h-statusline" }, qR = { class: "v4h-muted v4h-mono" }, JR = {
	key: 0,
	class: "v4h-alert-line"
}, YR = {
	key: 4,
	class: "v4h-panel"
}, XR = { class: "v4h-panel-head" }, ZR = { class: "v4h-actions" }, QR = { class: "v4h-muted v4h-note" }, $R = {
	key: 5,
	class: "v4h-panel"
}, ez = { class: "v4h-panel-head" }, tz = { class: "v4h-kv" }, nz = {
	key: 6,
	class: "v4h-panel"
}, rz = {
	key: 0,
	class: "v4h-muted"
}, iz = { class: "v4h-kv" }, az = { class: "v4h-fields" }, oz = { class: "v4h-actions" }, sz = {
	key: 19,
	class: "v4h-panel"
}, cz = { class: "v4h-panel-head" }, lz = { class: "v4h-pre" }, uz = { class: "v4h-actions" }, dz = { class: "v4h-actions" }, fz = {
	key: 21,
	class: "v4h-panel v4h-open"
}, pz = {
	__name: "NodeDrawer",
	props: { node: Object },
	emits: ["close"],
	setup(e) {
		let t = e, n = X(() => ({
			state: cO.state,
			diag: cO.diag,
			inspection: cO.inspection,
			packets: cO.packets
		})), r = X(() => JP(t.node.id, n.value)), i = {
			on: "Active",
			off: "Stopped",
			warn: "Attention",
			error: "Error",
			idle: "Idle"
		}, a = /* @__PURE__ */ Zt({
			listen: "0.0.0.0:51821",
			subnet: "10.77.0.0/24",
			subnet6: ""
		}), o = /* @__PURE__ */ N(""), s = /* @__PURE__ */ N(!1), c = /* @__PURE__ */ N(null);
		function l(e) {
			return cO.state?.services?.[e];
		}
		function u(e, t) {
			let n = l(e), r = l("vpn");
			return !cO.state?.initialized || !n ? !0 : e === "vpn" && n.external && !n.running ? t === "start" || !n.controllable : e === "mitm" && t !== "stop" && !r.networkNamespace || t === "stop" && !n.running || t === "start" && n.running;
		}
		let d = (e) => {
			let t = l(e);
			return t ? t.running ? "Running" : t.external ? "External process" : t.exitCode ? `Exit ${t.exitCode}` : "Stopped" : "Loading…";
		}, f = (e, t) => hO(`/api/manage/services/${e}/${t}`), p = () => hO("/api/manage/init", {
			listen: a.listen.trim(),
			subnet: a.subnet.trim(),
			...a.subnet6.trim() ? { subnet6: a.subnet6.trim() } : {}
		});
		async function m() {
			try {
				c.value = await YD("/api/manage/datastore");
			} catch (e) {
				ZD(e.message, "error");
			}
		}
		async function h() {
			window.confirm("Clear all in-memory HTTP proxy captures? Packet history on disk is unchanged.") && (await YD("/api/clear", { confirm: "clear" }), ZD("HTTP memory cleared. The packet database is unchanged.", "success"), m());
		}
		async function g() {
			s.value = !0;
			try {
				let e = new URL(o.value);
				if (!["http:", "https:"].includes(e.protocol) || e.username || e.password) throw Error("Use an HTTP(S) URL without credentials.");
				let t = await YD("/api/fetch", { url: e.href });
				ZD(`Fetched through the proxy: HTTP ${t.status}${t.sampleTruncated ? " · sample stopped at 1 MiB" : ""}.`, "success");
			} catch (e) {
				ZD(e.message, "error");
			}
			s.value = !1;
		}
		return z(() => t.node.id, () => {
			t.node.panels.some((e) => e.t === "datastore") && m(), dO("state");
		}, { immediate: !0 }), (t, l) => {
			let _ = B("v-icon"), v = B("v-btn"), y = B("v-chip"), b = B("v-alert"), x = B("v-text-field");
			return H(), U("div", VR, [
				G("header", HR, [
					G("span", UR, M(e.node.id), 1),
					G("div", WR, [G("h2", null, M(e.node.title), 1), G("div", GR, M(e.node.sub), 1)]),
					K(v, {
						icon: "",
						variant: "text",
						"aria-label": "Close card",
						onClick: l[0] ||= (e) => t.$emit("close")
					}, {
						default: R(() => [K(_, { icon: F(hD) }, null, 8, ["icon"])]),
						_: 1
					})
				]),
				G("div", KR, [
					K(y, {
						size: "small",
						variant: "tonal",
						class: j("v4h-chip-" + r.value.status)
					}, {
						default: R(() => [G("span", { class: j(["v4h-dot", r.value.status]) }, null, 2), q(M(i[r.value.status]), 1)]),
						_: 1
					}, 8, ["class"]),
					K(y, {
						size: "small",
						variant: "outlined"
					}, {
						default: R(() => [q(M(F(KP)[e.node.host]), 1)]),
						_: 1
					}),
					G("span", qR, M(r.value.metric), 1)
				]),
				F(cO).error ? (H(), U("div", JR, [K(b, {
					type: "error",
					variant: "tonal",
					density: "compact"
				}, {
					default: R(() => [q(M(F(cO).error), 1)]),
					_: 1
				})])) : J("", !0),
				(H(!0), U(V, null, ma(e.node.panels, (t, r) => (H(), U(V, { key: e.node.id + r }, [t.t === "form" ? (H(), W(aF, {
					key: 0,
					group: t.group,
					fields: t.fields,
					title: t.title
				}, null, 8, [
					"group",
					"fields",
					"title"
				])) : t.t === "peers" ? (H(), W(YF, { key: 1 })) : t.t === "logs" ? (H(), W(nI, {
					key: 2,
					mode: "logs"
				})) : t.t === "checks" ? (H(), W(nI, {
					key: 3,
					mode: "checks"
				})) : t.t === "service" ? (H(), U("section", YR, [
					G("div", XR, [G("h3", null, M(t.name === "vpn" ? "Server listener" : "Transparent MITM"), 1), K(y, {
						size: "x-small",
						variant: "tonal"
					}, {
						default: R(() => [q(M(d(t.name)), 1)]),
						_: 2
					}, 1024)]),
					G("div", ZR, [
						K(v, {
							color: "primary",
							disabled: u(t.name, "start"),
							onClick: (e) => f(t.name, "start")
						}, {
							default: R(() => [...l[5] ||= [q("Start", -1)]]),
							_: 1
						}, 8, ["disabled", "onClick"]),
						K(v, {
							disabled: u(t.name, "stop"),
							onClick: (e) => f(t.name, "stop")
						}, {
							default: R(() => [...l[6] ||= [q("Stop", -1)]]),
							_: 1
						}, 8, ["disabled", "onClick"]),
						K(v, {
							disabled: u(t.name, "restart"),
							onClick: (e) => f(t.name, "restart")
						}, {
							default: R(() => [...l[7] ||= [q("Restart", -1)]]),
							_: 1
						}, 8, ["disabled", "onClick"])
					]),
					G("p", QR, M(t.name === "vpn" ? "Accepts vpn4hound-cli connections. The server TUN stays in an isolated network; host routes and DNS stay unchanged. Only panel-owned services can be stopped here." : "Needs the listener running. Inspects selected client traffic in the isolated network; clients must trust the public CA. Restart after changing the scope."), 1)
				])) : t.t === "info" ? (H(), U("section", $R, [G("div", ez, [G("h3", null, M(t.title), 1)]), G("dl", tz, [(H(!0), U(V, null, ma(t.rows(n.value), ([e, t]) => (H(), U(V, { key: e }, [G("dt", null, M(e), 1), G("dd", null, M(t), 1)], 64))), 128))])])) : t.t === "peerstatus" ? (H(), U("section", nz, [
					l[8] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Connected peers")], -1),
					F(cO).state?.services?.vpn?.peers?.length ? J("", !0) : (H(), U("p", rz, "No peer connection status yet. Start the listener and connect a client.")),
					G("dl", iz, [(H(!0), U(V, null, ma(F(cO).state?.services?.vpn?.peers, (e) => (H(), U(V, { key: e.name }, [G("dt", null, M(e.online ? "● " : "○ ") + M(e.name), 1), G("dd", null, M(e.ip) + " · " + M(e.endpoint || "—"), 1)], 64))), 128))])
				])) : t.t === "ca" ? (H(), W(uI, { key: 7 })) : t.t === "preset" ? (H(), W(sI, { key: 8 })) : t.t === "keylog" ? (H(), W(hI, { key: 9 })) : t.t === "doc" ? (H(), W(SI, {
					key: 10,
					kind: t.kind
				}, null, 8, ["kind"])) : t.t === "security" ? (H(), W(rL, { key: 11 })) : t.t === "dnsops" ? (H(), W(vL, { key: 12 })) : t.t === "analyst" ? (H(), W(QL, { key: 13 })) : t.t === "privatepanel" ? (H(), W(bR, { key: 14 })) : t.t === "sniffer" ? (H(), W(MR, { key: 15 })) : t.t === "interfaces" ? (H(), W(BR, {
					key: 16,
					service: t.service
				}, null, 8, ["service"])) : t.t === "ops" ? (H(), W(VI, {
					key: 17,
					kind: t.kind
				}, null, 8, ["kind"])) : t.t === "init" && F(cO).state && !F(cO).state.initialized ? (H(), U("form", {
					key: 18,
					class: "v4h-panel",
					onSubmit: du(p, ["prevent"])
				}, [
					l[10] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Initialize server")], -1),
					G("div", az, [
						K(x, {
							modelValue: a.listen,
							"onUpdate:modelValue": l[1] ||= (e) => a.listen = e,
							label: "UDP listen"
						}, null, 8, ["modelValue"]),
						K(x, {
							modelValue: a.subnet,
							"onUpdate:modelValue": l[2] ||= (e) => a.subnet = e,
							label: "VPN subnet"
						}, null, 8, ["modelValue"]),
						K(x, {
							modelValue: a.subnet6,
							"onUpdate:modelValue": l[3] ||= (e) => a.subnet6 = e,
							label: "IPv6 subnet (optional)",
							placeholder: "fd00:77::/64",
							hint: "Gives peers dual-stack addresses",
							"persistent-hint": ""
						}, null, 8, ["modelValue"])
					]),
					G("div", oz, [K(v, {
						color: "primary",
						type: "submit"
					}, {
						default: R(() => [...l[9] ||= [q("Initialize", -1)]]),
						_: 1
					})]),
					l[11] ||= G("p", { class: "v4h-muted v4h-note" }, "Creates keys only when no configuration exists.", -1)
				], 32)) : t.t === "datastore" ? (H(), U("section", sz, [
					G("div", cz, [l[13] ||= G("h3", null, "Datastore", -1), K(v, {
						size: "x-small",
						variant: "text",
						onClick: m
					}, {
						default: R(() => [...l[12] ||= [q("Refresh", -1)]]),
						_: 1
					})]),
					G("pre", lz, M(c.value ? JSON.stringify(c.value, null, 2) : "Loading…"), 1),
					G("div", uz, [K(v, {
						href: "/api/manage/export",
						download: "http-captures.json"
					}, {
						default: R(() => [...l[14] ||= [q("Download proxy JSON", -1)]]),
						_: 1
					}), K(v, { onClick: h }, {
						default: R(() => [...l[15] ||= [q("Clear proxy memory", -1)]]),
						_: 1
					})]),
					l[16] ||= G("p", { class: "v4h-muted v4h-note" }, "Proxy captures live in memory. Packet history is read-only here; nothing on disk is deleted.", -1)
				])) : t.t === "fetch" ? (H(), U("form", {
					key: 20,
					class: "v4h-panel",
					onSubmit: du(g, ["prevent"])
				}, [
					l[18] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Sample fetch")], -1),
					K(x, {
						modelValue: o.value,
						"onUpdate:modelValue": l[4] ||= (e) => o.value = e,
						label: "URL to fetch through the proxy",
						type: "url",
						placeholder: "https://example.com"
					}, null, 8, ["modelValue"]),
					G("div", dz, [K(v, {
						color: "primary",
						type: "submit",
						loading: s.value,
						disabled: !o.value
					}, {
						default: R(() => [...l[17] ||= [q("Fetch & inspect", -1)]]),
						_: 1
					}, 8, ["loading", "disabled"])])
				], 32)) : t.t === "open" ? (H(), U("div", fz, [K(v, {
					block: "",
					variant: "tonal",
					color: "secondary",
					"prepend-icon": F(MD),
					onClick: (e) => F(nO)(t.source)
				}, {
					default: R(() => [q(M(t.label), 1)]),
					_: 2
				}, 1032, ["prepend-icon", "onClick"])])) : J("", !0)], 64))), 128))
			]);
		};
	}
}, mz = { class: "v4h-map" }, hz = { class: "v4h-map-bar" }, gz = { class: "v4h-chips" }, _z = { class: "v4h-list" }, vz = ["onClick"], yz = { class: "v4h-grow" }, bz = { class: "v4h-list-metric" }, xz = { class: "v4h-canvas" }, Sz = { class: "v4h-zoom" }, Cz = {
	class: "v4h-legend",
	role: "group",
	"aria-label": "Flow types"
}, wz = ["onClick"], Tz = {
	key: 1,
	class: "v4h-drawer"
}, Ez = { class: "v4h-drawer-head" }, Dz = { class: "v4h-panel" }, Oz = { class: "v4h-panel" }, kz = { class: "v4h-actions" }, Az = { class: "v4h-panel" }, jz = { class: "v4h-chips v4h-wrap" }, Mz = { class: "v4h-chips v4h-wrap mt-2" }, Nz = {
	__name: "MapView",
	setup(e) {
		let t = /* @__PURE__ */ N(null), n = /* @__PURE__ */ N(""), r = /* @__PURE__ */ N(!1), i = /* @__PURE__ */ N("node"), a = /* @__PURE__ */ N(null), o = X(() => GP.find((e) => e.id === a.value)), s = oO.map, c, l, u, d, f, p, m, h, g, _ = (e, t) => Math.max(-t, Math.min(t, e)), v = (e) => s.layers.includes(e.layer), y = (e) => s.kinds.includes(e.kind) && v(e.source) && v(e.target), b = (e, t) => e.length > t ? e.slice(0, t - 1) + "…" : e;
		function x(e) {
			let t = e.source, n = e.target, r = 204 * s.scale / 2, i = 80 * s.scale / 2, a = n.x - t.x, o = n.y - t.y;
			if (e.route === "hv") {
				let e = t.x + r, a = t.y, o = n.x, s = n.y + i;
				return {
					d: `M${e},${a}H${o - 36}Q${o},${a} ${o},${a - 36}V${s}`,
					mx: (e + o) / 2,
					my: a,
					len: Math.abs(o - e) + Math.abs(a - s)
				};
			}
			let c = Math.abs(o) > 120 * s.scale, l, u, d, f, p, m;
			if (c) {
				let e = o > 0;
				l = t.x + _(a * .1, r * .6), u = t.y + (e ? i : -i), d = n.x + _(-a * .1, r * .6), f = n.y + (e ? -i : i), p = [l, u + (f - u) / 2], m = [d, f - (f - u) / 2];
			} else {
				let e = a > 0;
				u = t.y + _(o * .25, i * .6), l = t.x + (e ? r : -r), f = n.y + _(-o * .25, i * .6), d = n.x + (e ? -r : r), p = [l + (d - l) / 2, u], m = [d - (d - l) / 2, f];
			}
			return {
				d: `M${l},${u}C${p} ${m} ${d},${f}`,
				mx: (l + 3 * p[0] + 3 * m[0] + d) / 8,
				my: (u + 3 * p[1] + 3 * m[1] + f) / 8,
				len: Math.hypot(d - l, f - u)
			};
		}
		function S() {
			m.attr("transform", (e) => `translate(${e.x},${e.y}) scale(${s.scale})`), h.each(function(e) {
				let { d: t, mx: n, my: r, len: i } = x(e), a = SA(this);
				a.selectAll("path").attr("d", t), a.select(".v4h-label").attr("transform", `translate(${n},${r})`).classed("tight", (e.label?.length ?? 0) * 6.2 + 18 > i);
			});
		}
		function C() {
			c = SA(t.value), c.selectAll("*").remove(), c.append("defs").selectAll("marker").data(Object.entries(BP)).join("marker").attr("id", ([e]) => `v4h-arrow-${e}`).attr("viewBox", "0 0 10 10").attr("refX", 9).attr("refY", 5).attr("markerWidth", 7).attr("markerHeight", 7).attr("orient", "auto-start-reverse").append("path").attr("d", "M0,0L10,5L0,10z").attr("fill", ([, e]) => e.color), l = c.append("g").attr("class", "v4h-root");
			let e = l.append("g").attr("class", "v4h-lanes").selectAll("g").data(zP).join("g").attr("class", (e) => `v4h-lane layer-${e.id}`);
			e.append("rect").attr("x", 20).attr("y", (e) => e.y).attr("width", RP).attr("height", (e) => e.h).attr("rx", 26), e.append("text").attr("class", "v4h-lane-title").attr("x", 46).attr("y", (e) => e.y + 32).text((e) => e.title), e.append("text").attr("class", "v4h-lane-note").attr("x", 46).attr("y", (e) => e.y + 52).text((e) => e.note), f = GP.map((e) => {
				let t = s.pos[e.id];
				return {
					...e,
					hx: e.x,
					hy: e.y,
					x: t?.x ?? e.x,
					y: t?.y ?? e.y,
					fx: s.pin ? t?.x : void 0,
					fy: s.pin ? t?.y : void 0
				};
			});
			let n = new Map(f.map((e) => [e.id, e]));
			p = qP.map((e) => ({
				...e,
				source: n.get(e.from),
				target: n.get(e.to)
			})), h = l.append("g").attr("class", "v4h-edges").selectAll("g").data(p).join("g").attr("class", (e) => `v4h-edge k-${e.kind}`), h.append("path").attr("class", "v4h-base").attr("marker-end", (e) => `url(#v4h-arrow-${e.kind})`).attr("marker-start", (e) => e.both ? `url(#v4h-arrow-${e.kind})` : null), h.append("path").attr("class", "v4h-flow"), h.append("path").attr("class", "v4h-hit").on("mouseenter", (e, t) => D(t)).on("mouseleave", ee);
			let r = h.filter((e) => e.label).append("g").attr("class", "v4h-label");
			r.append("rect").attr("height", 18).attr("rx", 9).attr("y", -9).attr("x", (e) => -(e.label.length * 3.1 + 9)).attr("width", (e) => e.label.length * 6.2 + 18), r.append("text").attr("text-anchor", "middle").attr("dy", "0.32em").text((e) => e.label), m = l.append("g").attr("class", "v4h-nodes").selectAll("g").data(f, (e) => e.id).join("g").attr("class", (e) => `v4h-node layer-${e.layer}`).attr("tabindex", 0).attr("role", "button").attr("aria-label", (e) => `${e.title}. Open configuration card`).on("click", (e, t) => k(t.id)).on("keydown", (e, t) => {
				(e.key === "Enter" || e.key === " ") && (e.preventDefault(), k(t.id));
			}).on("mouseenter", (e, t) => E(t.id)).on("mouseleave", ee).on("focus", (e, t) => E(t.id)).on("blur", ee), m.append("title").text((e) => `${e.title} — ${e.sub}`), m.append("rect").attr("class", "v4h-card").attr("x", -102).attr("y", -40).attr("width", 204).attr("height", 80).attr("rx", 16), m.append("path").attr("class", "v4h-watermark").attr("d", (e) => e.icon).attr("transform", "translate(50,-12) scale(2)"), m.append("circle").attr("class", "v4h-numbg").attr("cx", -78).attr("cy", -16).attr("r", 12), m.append("text").attr("class", "v4h-num").attr("x", -78).attr("y", -16).attr("dy", "0.35em").attr("text-anchor", "middle").text((e) => e.id), m.append("text").attr("class", "v4h-title").attr("x", -58).attr("y", -16).attr("dy", "0.35em").text((e) => b(e.title, 22)), m.append("text").attr("class", "v4h-sub").attr("x", -86).attr("y", 5).text((e) => b(e.sub, 31)), m.append("text").attr("class", "v4h-metric").attr("x", -86).attr("y", 27), m.append("text").attr("class", "v4h-host").attr("x", 88).attr("y", 27).attr("text-anchor", "end").text((e) => KP[e.host]), m.append("circle").attr("class", "v4h-status").attr("cx", 84).attr("cy", -16).attr("r", 5), m.call(LA().clickDistance(4).on("start", (e, t) => {
				e.active || d.alphaTarget(.25).restart(), t.fx = t.x, t.fy = t.y;
			}).on("drag", (e, t) => {
				t.fx = e.x, t.fy = e.y;
			}).on("end", (e, t) => {
				e.active || d.alphaTarget(0), s.pin ? s.pos[t.id] = {
					x: Math.round(t.x),
					y: Math.round(t.y)
				} : t.fx = t.fy = null;
			})), d = _P(f).alphaDecay(.06).force("x", vP((e) => e.hx).strength(s.anchor)).force("y", yP((e) => e.hy).strength(s.anchor)).force("collide", uP(84)).on("tick", S), u = NP().scaleExtent([.2, 2.5]).on("zoom", (e) => l.attr("transform", e.transform)), c.call(u).on("dblclick.zoom", null), te(), re(), ne(), O(), S();
		}
		let w = (e) => [e, ...p.filter((t) => t.from === e || t.to === e).flatMap((e) => [e.from, e.to])];
		function T(e, t) {
			l.classed("has-focus", !!e), m.classed("hot", (t) => !!e && e.includes(t.id)), h.classed("hot", (n) => !!e && t(n));
		}
		let E = (e) => T(w(e), (t) => t.from === e || t.to === e), D = (e) => T([e.from, e.to], (t) => t === e), ee = () => T(null);
		function te() {
			l.classed("no-labels", !s.labels).classed("animate", s.animate).classed("no-metrics", !s.metrics).classed("no-lanes", !s.lanes);
		}
		function ne() {
			m.style("display", (e) => v(e) ? null : "none"), h.style("display", (e) => y(e) ? null : "none"), l.selectAll(".v4h-lane").style("display", (e) => s.layers.includes(e.id) ? null : "none");
		}
		function O() {
			let e = (n.value || "").trim().toLowerCase(), t = new Set(f.filter((t) => `${t.id} ${t.title} ${t.sub} ${KP[t.host]}`.toLowerCase().includes(e)).map((e) => e.id));
			m.classed("faded", (n) => !!e && !t.has(n.id)), h.classed("faded", (n) => !!e && !(t.has(n.from) && t.has(n.to)));
		}
		function re() {
			if (!m) return;
			let e = {
				state: cO.state,
				diag: cO.diag,
				inspection: cO.inspection,
				packets: cO.packets,
				now: cO.now
			}, t = /* @__PURE__ */ new Map();
			m.each(function(n) {
				let r = JP(n.id, e);
				t.set(n.id, r.status);
				let i = SA(this);
				i.attr("data-status", r.status), i.select(".v4h-metric").text(b(r.metric, 22));
			}), h.classed("live", (e) => t.get(e.from) === "on" && ["on", "warn"].includes(t.get(e.to)));
		}
		function k(e) {
			a.value = e, i.value = "node", r.value = !0, m.classed("selected", (t) => t.id === e);
		}
		z(eO, (e) => {
			e && GP.some((t) => t.id === e) && (k(e), eO.value = null);
		});
		function ie() {
			a.value = null, i.value = "map", r.value = !0;
		}
		z(r, (e) => {
			e || (a.value = null, m?.classed("selected", !1));
		});
		function ae(e = !0) {
			let n = t.value.getBoundingClientRect(), r = f.filter(v);
			if (!r.length || !n.width) return;
			let i = Math.min(...r.map((e) => e.x)) - 102 - 130, a = Math.max(...r.map((e) => e.x)) + 102 + 130, o = Math.min(...r.map((e) => e.y)) - 40 - 130, s = Math.max(...r.map((e) => e.y)) + 40 + 130, l = Math.min(n.width / (a - i), n.height / (s - o), 1.4), d = CP.translate(n.width / 2 - l * (i + a) / 2, n.height / 2 - l * (o + s) / 2).scale(l);
			(e ? c.transition().duration(550) : c).call(u.transform, d);
		}
		let oe = (e) => c.transition().duration(220).call(u.scaleBy, e);
		function se() {
			s.pos = {};
			for (let e of f) e.fx = e.fy = null;
			d.alpha(.8).restart(), setTimeout(() => ae(), 500);
		}
		z(() => cO.state, re), z(() => cO.diag, re), z(() => cO.inspection, re), z(() => cO.packets, re), z(() => cO.now, re), z(() => [
			s.labels,
			s.animate,
			s.metrics,
			s.lanes
		], te), z(() => [[...s.layers], [...s.kinds]], ne), z(n, O), z(() => s.scale, () => {
			S();
		}), z(() => s.anchor, (e) => {
			d.force("x").strength(e), d.force("y").strength(e), d.alpha(.5).restart();
		}), z(() => s.pin, (e) => {
			if (!e) {
				for (let e of f) e.fx = e.fy = null;
				d.alpha(.6).restart();
			}
		});
		function ce(e) {
			e.key === "Escape" && (r.value = !1);
		}
		Qi(async () => {
			await Zn(), C(), ae(!1), g = new ResizeObserver(() => {
				f.some((e) => s.pos[e.id]) || ae(!1);
			}), g.observe(t.value), window.addEventListener("keydown", ce);
		}), na(() => {
			d?.stop(), g?.disconnect(), window.removeEventListener("keydown", ce);
		});
		let le = X(() => {
			let e = {
				state: cO.state,
				diag: cO.diag,
				inspection: cO.inspection,
				packets: cO.packets,
				now: cO.now
			}, t = (n.value || "").trim().toLowerCase(), r = (e) => `${e.id} ${e.title} ${e.sub} ${KP[e.host]}`.toLowerCase().includes(t);
			return zP.filter((e) => s.layers.includes(e.id)).map((t) => ({
				...t,
				nodes: GP.filter((e) => e.layer === t.id && r(e)).map((t) => ({
					...t,
					...JP(t.id, e)
				}))
			})).filter((e) => e.nodes.length);
		}), ue = zP.map((e) => ({
			value: e.id,
			title: e.title
		})), de = Object.entries(BP).map(([e, t]) => ({
			value: e,
			title: t.title,
			color: t.color
		})), fe = (e, t) => e.includes(t) ? e.splice(e.indexOf(t), 1) : e.push(t);
		return (e, a) => {
			let c = B("v-text-field"), l = B("v-chip"), u = B("v-spacer"), d = B("v-btn"), f = B("v-icon"), p = B("v-switch"), m = B("v-slider"), h = B("v-navigation-drawer");
			return H(), U("div", mz, [
				G("div", hz, [
					K(c, {
						modelValue: n.value,
						"onUpdate:modelValue": a[0] ||= (e) => n.value = e,
						class: "v4h-search",
						placeholder: "Find a node: mitm, sqlite, client…",
						"prepend-inner-icon": F(OD),
						clearable: "",
						"hide-details": ""
					}, null, 8, ["modelValue", "prepend-inner-icon"]),
					G("div", gz, [(H(!0), U(V, null, ma(F(ue), (e) => (H(), W(l, {
						key: e.value,
						size: "small",
						variant: F(s).layers.includes(e.value) ? "flat" : "tonal",
						color: F(s).layers.includes(e.value) ? "primary" : void 0,
						onClick: (t) => fe(F(s).layers, e.value)
					}, {
						default: R(() => [q(M(e.title.split(" · ")[0]) + " " + M(e.title.split(" · ")[1]), 1)]),
						_: 2
					}, 1032, [
						"variant",
						"color",
						"onClick"
					]))), 128))]),
					K(u),
					K(d, {
						"prepend-icon": F(CD),
						onClick: a[1] ||= (e) => ae()
					}, {
						default: R(() => [...a[15] ||= [q("Fit", -1)]]),
						_: 1
					}, 8, ["prepend-icon"]),
					K(d, {
						"prepend-icon": F(RD),
						onClick: se
					}, {
						default: R(() => [...a[16] ||= [q("Reset layout", -1)]]),
						_: 1
					}, 8, ["prepend-icon"]),
					K(d, {
						color: "primary",
						"prepend-icon": F(qD),
						onClick: ie
					}, {
						default: R(() => [...a[17] ||= [q("Configure map", -1)]]),
						_: 1
					}, 8, ["prepend-icon"])
				]),
				G("div", _z, [(H(!0), U(V, null, ma(le.value, (e) => (H(), U("section", {
					key: e.id,
					class: j(`layer-${e.id}`)
				}, [G("h2", null, M(e.title), 1), (H(!0), U(V, null, ma(e.nodes, (e) => (H(), U("button", {
					key: e.id,
					type: "button",
					class: "v4h-list-node",
					onClick: (t) => k(e.id)
				}, [
					K(f, {
						icon: e.icon,
						size: "22"
					}, null, 8, ["icon"]),
					G("span", yz, [G("strong", null, M(e.title), 1), G("small", null, M(e.sub), 1)]),
					G("span", bz, [G("i", { class: j(["v4h-dot", e.status]) }, null, 2), q(M(e.metric), 1)])
				], 8, vz))), 128))], 2))), 128))]),
				G("div", xz, [
					(H(), U("svg", {
						ref_key: "svgEl",
						ref: t,
						class: "v4h-svg",
						role: "group",
						"aria-label": "Vpn4Hound component map"
					}, null, 512)),
					G("div", Sz, [K(d, {
						icon: "",
						size: "small",
						"aria-label": "Zoom in",
						onClick: a[2] ||= (e) => oe(1.35)
					}, {
						default: R(() => [K(f, { icon: F(AD) }, null, 8, ["icon"])]),
						_: 1
					}), K(d, {
						icon: "",
						size: "small",
						"aria-label": "Zoom out",
						onClick: a[3] ||= (e) => oe(1 / 1.35)
					}, {
						default: R(() => [K(f, { icon: F(kD) }, null, 8, ["icon"])]),
						_: 1
					})]),
					G("div", Cz, [(H(!0), U(V, null, ma(F(de), (e) => (H(), U("button", {
						key: e.value,
						type: "button",
						class: j({ off: !F(s).kinds.includes(e.value) }),
						onClick: (t) => fe(F(s).kinds, e.value)
					}, [G("i", { style: A({ background: e.color }) }, null, 4), q(M(e.title), 1)], 10, wz))), 128))]),
					a[18] ||= G("div", { class: "v4h-hint" }, "Click a node to configure it · drag to rearrange · scroll to zoom", -1)
				]),
				K(h, {
					modelValue: r.value,
					"onUpdate:modelValue": a[14] ||= (e) => r.value = e,
					location: "right",
					temporary: "",
					width: "520",
					class: "v4h-side"
				}, {
					default: R(() => [i.value === "node" && o.value ? (H(), W(pz, {
						key: 0,
						node: o.value,
						onClose: a[4] ||= (e) => r.value = !1
					}, null, 8, ["node"])) : (H(), U("div", Tz, [
						G("header", Ez, [a[20] ||= G("div", { class: "v4h-grow" }, [G("h2", null, "Configure map"), G("div", { class: "v4h-muted" }, "Saved in this browser")], -1), K(d, {
							variant: "text",
							onClick: a[5] ||= (e) => r.value = !1
						}, {
							default: R(() => [...a[19] ||= [q("Close", -1)]]),
							_: 1
						})]),
						G("section", Dz, [
							a[21] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Display")], -1),
							K(p, {
								modelValue: F(s).labels,
								"onUpdate:modelValue": a[6] ||= (e) => F(s).labels = e,
								label: "Edge labels",
								color: "primary",
								inset: "",
								"hide-details": ""
							}, null, 8, ["modelValue"]),
							K(p, {
								modelValue: F(s).animate,
								"onUpdate:modelValue": a[7] ||= (e) => F(s).animate = e,
								label: "Animate live flows",
								color: "primary",
								inset: "",
								"hide-details": ""
							}, null, 8, ["modelValue"]),
							K(p, {
								modelValue: F(s).metrics,
								"onUpdate:modelValue": a[8] ||= (e) => F(s).metrics = e,
								label: "Live metric on each node",
								color: "primary",
								inset: "",
								"hide-details": ""
							}, null, 8, ["modelValue"]),
							K(p, {
								modelValue: F(s).lanes,
								"onUpdate:modelValue": a[9] ||= (e) => F(s).lanes = e,
								label: "Lane backgrounds",
								color: "primary",
								inset: "",
								"hide-details": ""
							}, null, 8, ["modelValue"]),
							K(m, {
								modelValue: F(s).scale,
								"onUpdate:modelValue": a[10] ||= (e) => F(s).scale = e,
								label: "Node size",
								min: "0.7",
								max: "1.3",
								step: "0.05",
								"thumb-label": "",
								"hide-details": "",
								color: "primary",
								class: "mt-3"
							}, null, 8, ["modelValue"])
						]),
						G("section", Oz, [
							a[24] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Layout")], -1),
							K(p, {
								modelValue: F(s).pin,
								"onUpdate:modelValue": a[11] ||= (e) => F(s).pin = e,
								label: "Keep nodes where I drop them",
								color: "primary",
								inset: "",
								"hide-details": ""
							}, null, 8, ["modelValue"]),
							K(m, {
								modelValue: F(s).anchor,
								"onUpdate:modelValue": a[12] ||= (e) => F(s).anchor = e,
								label: "Spring strength",
								min: "0.01",
								max: "0.2",
								step: "0.01",
								"thumb-label": "",
								"hide-details": "",
								color: "primary",
								class: "mt-3"
							}, null, 8, ["modelValue"]),
							G("div", kz, [K(d, { onClick: se }, {
								default: R(() => [...a[22] ||= [q("Reset layout", -1)]]),
								_: 1
							}), K(d, {
								variant: "text",
								onClick: a[13] ||= (e) => {
									F(sO)("map"), Zn(() => {
										te(), ne(), S();
									});
								}
							}, {
								default: R(() => [...a[23] ||= [q("Reset all map settings", -1)]]),
								_: 1
							})])
						]),
						G("section", Az, [
							a[25] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Layers & flows")], -1),
							G("div", jz, [(H(!0), U(V, null, ma(F(ue), (e) => (H(), W(l, {
								key: e.value,
								variant: F(s).layers.includes(e.value) ? "flat" : "tonal",
								color: F(s).layers.includes(e.value) ? "primary" : void 0,
								onClick: (t) => fe(F(s).layers, e.value)
							}, {
								default: R(() => [q(M(e.title), 1)]),
								_: 2
							}, 1032, [
								"variant",
								"color",
								"onClick"
							]))), 128))]),
							G("div", Mz, [(H(!0), U(V, null, ma(F(de), (e) => (H(), W(l, {
								key: e.value,
								variant: F(s).kinds.includes(e.value) ? "flat" : "tonal",
								color: F(s).kinds.includes(e.value) ? "primary" : void 0,
								onClick: (t) => fe(F(s).kinds, e.value)
							}, {
								default: R(() => [q(M(e.title), 1)]),
								_: 2
							}, 1032, [
								"variant",
								"color",
								"onClick"
							]))), 128))])
						])
					]))]),
					_: 1
				}, 8, ["modelValue"])
			]);
		};
	}
}, Pz = ["aria-busy"], Fz = { class: "v4h-detail-top" }, Iz = { class: "v4h-eyebrow" }, Lz = { class: "v4h-actions" }, Rz = { class: "v4h-muted" }, zz = { class: "v4h-statusline" }, Bz = { class: "v4h-muted" }, Vz = { class: "v4h-detail-title" }, Hz = { class: "v4h-muted" }, Uz = {
	key: 0,
	class: "v4h-muted"
}, Wz = {
	key: 2,
	class: "v4h-panel"
}, Gz = { class: "v4h-panel-head" }, Kz = { class: "v4h-statusline" }, qz = { class: "v4h-muted" }, Jz = { class: "v4h-mono" }, Yz = { class: "v4h-pre" }, Xz = { class: "v4h-pre" }, Zz = {
	key: 1,
	class: "v4h-pre"
}, Qz = {
	key: 1,
	class: "v4h-pre"
}, $z = { class: "v4h-kv" }, eB = {
	key: 4,
	class: "v4h-headers"
}, tB = {
	key: 0,
	class: "v4h-kv"
}, nB = {
	key: 1,
	class: "v4h-muted"
}, rB = { class: "v4h-body-bar" }, iB = {
	key: 5,
	class: "v4h-muted"
}, aB = {
	key: 6,
	class: "v4h-pre v4h-payload"
}, oB = { class: "v4h-actions mt-3" }, sB = {
	__name: "RecordDetail",
	props: {
		record: Object,
		busy: Boolean,
		src: String,
		position: String,
		canPrev: Boolean,
		canNext: Boolean,
		wide: Boolean
	},
	emits: [
		"close",
		"step",
		"wide",
		"download"
	],
	setup(e, { emit: t }) {
		let n = e, r = t, i = X(() => n.src === "packets"), a = /* @__PURE__ */ N("request"), o = /* @__PURE__ */ N("text"), s = /* @__PURE__ */ N(null), c = /* @__PURE__ */ N(!1), l = X(() => n.src === "flows" && /passthrough/i.test(n.record?.mode || ""));
		async function u() {
			c.value = !0;
			try {
				s.value = await YD("/api/keylog/flow/" + n.record.id);
			} catch (e) {
				ZD(e.message, "error");
			}
			c.value = !1;
		}
		let d = (e) => (e || []).map(([e, t]) => `${e}: ${t}`).join("\n"), f = X(() => n.record?.[a.value + "Body"] || {}), p = X(() => (i.value ? n.record?.payload_text : f.value.text) || ""), m = X(() => (i.value ? n.record?.payload_hex : f.value.hex) || ""), h = X(() => n.record?.[a.value + "Headers"] || []), g = X(() => n.record ? pF(n.record, n.src) : null), _ = X(() => {
			try {
				return JSON.stringify(JSON.parse(p.value), null, 2);
			} catch {
				return null;
			}
		}), v = X(() => o.value === "hex" ? FF(m.value) : o.value === "json" ? _.value ?? "Not valid JSON.\n\n" + p.value : p.value), y = X(() => n.record ? (i.value ? [
			"id",
			"created_at",
			"src_ip",
			"src_port",
			"dst_ip",
			"dst_port",
			"proto",
			"length",
			"interface",
			"direction",
			"ttl",
			"tcp_flags",
			"icmp_type",
			"domain",
			"domain_source",
			"tls_version",
			"tls_ja4",
			"tls_alpn",
			"dns_answer",
			"http_host"
		] : [
			"id",
			"url",
			"sni",
			"method",
			"status",
			"mode",
			"client",
			"durationMs",
			"upBytes",
			"downBytes",
			"alpn",
			"error",
			"errorStage",
			"errorNumber"
		]).filter((e) => n.record[e] !== void 0 && n.record[e] !== "" && n.record[e] !== null).map((e) => [e, n.record[e]]) : []), b = X(() => i.value ? n.record?.proto === "quic" ? "QUIC / HTTP3 cannot be decrypted by the MITM. Turn on \"Block QUIC\" in the Gateway node so the app falls back to TCP + TLS, then open it with MITM." : n.record?.proto === "tls" ? "Encrypted TLS. Use \"Open everything\" on the MITM node (client must trust the public CA; only TLS 1.3 is opened), or the client key log for pinned apps. Host, JA4 and ALPN above are still visible." : "No payload was retained for this packet." : "No body retained. Enable body retention on the MITM SQLite node for future records."), x = (e) => /dns|get|success|decrypted/i.test(e || "") ? "success" : /tls|encrypted/i.test(e || "") ? "secondary" : /error|fail|4\d\d|5\d\d/i.test(e || "") ? "error" : "primary";
		z(() => n.record?.id + n.src, () => {
			a.value = "request", s.value = null, o.value = _.value ? "json" : p.value || !m.value ? "text" : "hex";
		});
		async function S() {
			try {
				await navigator.clipboard.writeText(v.value), ZD("Copied.", "success");
			} catch {
				ZD("Clipboard unavailable here.", "error");
			}
		}
		return (t, n) => {
			let p = B("v-icon"), C = B("v-btn"), w = B("v-progress-linear"), T = B("v-chip"), E = B("v-alert"), D = B("v-expansion-panel"), ee = B("v-expansion-panels"), te = B("v-tab"), ne = B("v-tabs"), O = B("v-btn-toggle");
			return H(), U("section", {
				class: "v4h-detail",
				"aria-busy": e.busy,
				"aria-label": "Traffic record detail"
			}, [
				G("div", Fz, [G("span", Iz, "RECORD " + M(e.record?.id ?? "…"), 1), G("div", Lz, [
					K(C, {
						icon: "",
						size: "small",
						variant: "text",
						disabled: !e.canPrev,
						"aria-label": "Previous record",
						title: "Alt + Left",
						onClick: n[0] ||= (e) => r("step", -1)
					}, {
						default: R(() => [K(p, { icon: F(pD) }, null, 8, ["icon"])]),
						_: 1
					}, 8, ["disabled"]),
					G("span", Rz, M(e.position), 1),
					K(C, {
						icon: "",
						size: "small",
						variant: "text",
						disabled: !e.canNext,
						"aria-label": "Next record",
						title: "Alt + Right",
						onClick: n[1] ||= (e) => r("step", 1)
					}, {
						default: R(() => [K(p, { icon: F(mD) }, null, 8, ["icon"])]),
						_: 1
					}, 8, ["disabled"]),
					K(C, {
						icon: "",
						size: "small",
						variant: "text",
						color: e.wide ? "primary" : void 0,
						"aria-label": "Toggle wide view",
						onClick: n[2] ||= (e) => r("wide")
					}, {
						default: R(() => [K(p, { icon: F(dD) }, null, 8, ["icon"])]),
						_: 1
					}, 8, ["color"]),
					K(C, {
						icon: "",
						size: "small",
						variant: "text",
						"aria-label": "Close detail",
						onClick: n[3] ||= (e) => r("close")
					}, {
						default: R(() => [K(p, { icon: F(hD) }, null, 8, ["icon"])]),
						_: 1
					})
				])]),
				e.busy ? (H(), W(w, {
					key: 0,
					indeterminate: "",
					color: "primary"
				})) : J("", !0),
				e.record ? (H(), U(V, { key: 1 }, [
					G("div", zz, [
						K(T, {
							size: "small",
							color: i.value ? x(e.record.proto) : x(g.value.state),
							variant: "tonal"
						}, {
							default: R(() => [q(M(i.value ? e.record.proto?.toUpperCase() + " packet" : g.value.state), 1)]),
							_: 1
						}, 8, ["color"]),
						g.value.status ? (H(), W(T, {
							key: 0,
							size: "small",
							color: g.value.status >= 400 ? "error" : "success",
							variant: "tonal"
						}, {
							default: R(() => [q("HTTP " + M(g.value.status), 1)]),
							_: 1
						}, 8, ["color"])) : J("", !0),
						G("span", Bz, M(F(SF)(g.value.length)), 1)
					]),
					G("h2", Vz, M(i.value ? g.value.source + " → " + g.value.destination : e.record.url), 1),
					G("p", Hz, M(i.value ? e.record.summary : e.record.mode), 1),
					e.record.error ? (H(), W(E, {
						key: 0,
						type: "warning",
						variant: "tonal",
						density: "compact"
					}, {
						default: R(() => [q(M(e.record.errorStage || "Connection failure") + " · " + M(e.record.error) + M(e.record.errorNumber ? " · code " + e.record.errorNumber : ""), 1), e.record.note ? (H(), U("div", Uz, M(e.record.note), 1)) : J("", !0)]),
						_: 1
					})) : e.record.closeReason ? (H(), W(E, {
						key: 1,
						type: "info",
						variant: "tonal",
						density: "compact"
					}, {
						default: R(() => [q("Closed (" + M(e.record.closeReason) + ") · not a failure", 1)]),
						_: 1
					})) : J("", !0),
					l.value ? (H(), U("section", Wz, [
						G("div", Gz, [n[8] ||= G("h3", null, "Encrypted · open with key log", -1), K(C, {
							color: "primary",
							loading: c.value,
							onClick: u
						}, {
							default: R(() => [...n[7] ||= [q("Decrypt with key log", -1)]]),
							_: 1
						}, 8, ["loading"])]),
						s.value?.error ? (H(), W(E, {
							key: 0,
							type: "warning",
							variant: "tonal",
							density: "compact"
						}, {
							default: R(() => [q(M(s.value.error), 1)]),
							_: 1
						})) : J("", !0),
						s.value && !s.value.error ? (H(), U(V, { key: 1 }, [
							G("div", Kz, [
								K(T, {
									size: "small",
									color: "success",
									variant: "tonal"
								}, {
									default: R(() => [q(M(s.value.version), 1)]),
									_: 1
								}),
								K(T, {
									size: "small",
									variant: "outlined"
								}, {
									default: R(() => [q(M(s.value.suite), 1)]),
									_: 1
								}),
								G("span", qz, M(F(SF)(s.value.clientBytes)) + " sent · " + M(F(SF)(s.value.serverBytes)) + " received" + M(s.value.truncated ? " · retained prefix only" : ""), 1)
							]),
							s.value.decoderNote ? (H(), W(E, {
								key: 0,
								type: "info",
								variant: "tonal",
								density: "compact"
							}, {
								default: R(() => [q("Decoder stopped: " + M(s.value.decoderNote), 1)]),
								_: 1
							})) : J("", !0),
							(H(!0), U(V, null, ma(s.value.exchanges, (e, t) => (H(), U("div", {
								key: t,
								class: "v4h-exchange"
							}, [
								G("strong", Jz, M(e.method) + " " + M(e.url), 1),
								e.status ? (H(), W(T, {
									key: 0,
									size: "x-small",
									color: e.status >= 400 ? "error" : "success",
									variant: "tonal"
								}, {
									default: R(() => [q(M(e.status), 1)]),
									_: 2
								}, 1032, ["color"])) : J("", !0),
								G("pre", Yz, M(d(e.requestHeaders)), 1),
								G("pre", Xz, M(d(e.responseHeaders)), 1),
								e.responseBody?.text ? (H(), U("pre", Zz, M(e.responseBody.text), 1)) : J("", !0)
							]))), 128)),
							!s.value.exchanges.length && s.value.preview ? (H(), U("pre", Qz, M(s.value.preview), 1)) : J("", !0)
						], 64)) : J("", !0)
					])) : J("", !0),
					K(ee, {
						variant: "accordion",
						class: "mt-3"
					}, {
						default: R(() => [K(D, { title: "Metadata" }, {
							text: R(() => [G("dl", $z, [(H(!0), U(V, null, ma(y.value, ([e, t]) => (H(), U(V, { key: e }, [G("dt", null, M(e), 1), G("dd", null, M(t), 1)], 64))), 128))])]),
							_: 1
						})]),
						_: 1
					}),
					i.value ? J("", !0) : (H(), W(ne, {
						key: 3,
						modelValue: a.value,
						"onUpdate:modelValue": n[4] ||= (e) => a.value = e,
						density: "compact",
						color: "primary",
						class: "mt-3"
					}, {
						default: R(() => [K(te, { value: "request" }, {
							default: R(() => [...n[9] ||= [q("Request", -1)]]),
							_: 1
						}), K(te, { value: "response" }, {
							default: R(() => [...n[10] ||= [q("Response", -1)]]),
							_: 1
						})]),
						_: 1
					}, 8, ["modelValue"])),
					i.value ? J("", !0) : (H(), U("div", eB, [n[11] ||= G("h3", null, "Headers", -1), h.value.length ? (H(), U("dl", tB, [(H(!0), U(V, null, ma(h.value, ([e, t], n) => (H(), U(V, { key: n }, [G("dt", null, M(e), 1), G("dd", null, M(t), 1)], 64))), 128))])) : (H(), U("p", nB, "No headers retained."))])),
					G("div", rB, [
						G("h3", null, M(i.value ? "Packet payload" : "Body"), 1),
						K(O, {
							modelValue: o.value,
							"onUpdate:modelValue": n[5] ||= (e) => o.value = e,
							mandatory: "",
							density: "compact",
							variant: "outlined",
							divided: "",
							color: "primary"
						}, {
							default: R(() => [
								K(C, {
									value: "text",
									size: "small"
								}, {
									default: R(() => [...n[12] ||= [q("Text", -1)]]),
									_: 1
								}),
								K(C, {
									value: "json",
									size: "small",
									disabled: !_.value
								}, {
									default: R(() => [...n[13] ||= [q("JSON", -1)]]),
									_: 1
								}, 8, ["disabled"]),
								K(C, {
									value: "hex",
									size: "small",
									disabled: !m.value
								}, {
									default: R(() => [...n[14] ||= [q("Hex", -1)]]),
									_: 1
								}, 8, ["disabled"])
							]),
							_: 1
						}, 8, ["modelValue"]),
						K(C, {
							icon: "",
							size: "small",
							variant: "text",
							disabled: !v.value,
							"aria-label": "Copy",
							onClick: S
						}, {
							default: R(() => [K(p, { icon: F(vD) }, null, 8, ["icon"])]),
							_: 1
						}, 8, ["disabled"])
					]),
					i.value ? J("", !0) : (H(), U("p", iB, M(F(SF)(f.value.capturedBytes)) + " retained / " + M(F(SF)(f.value.bytes)) + " transferred" + M(f.value.truncated ? " · truncated" : ""), 1)),
					v.value ? (H(), U("pre", aB, M(v.value), 1)) : (H(), W(E, {
						key: 7,
						type: "info",
						variant: "tonal",
						density: "compact"
					}, {
						default: R(() => [q(M(b.value), 1)]),
						_: 1
					})),
					G("div", oB, [K(C, {
						size: "small",
						"prepend-icon": F(xD),
						onClick: n[6] ||= (e) => r("download")
					}, {
						default: R(() => [...n[15] ||= [q("Record JSON", -1)]]),
						_: 1
					}, 8, ["prepend-icon"])])
				], 64)) : J("", !0)
			], 8, Pz);
		};
	}
}, cB = { class: "v4h-traffic" }, lB = {
	key: 0,
	class: "v4h-cards"
}, uB = ["onClick"], dB = { class: "v4h-stat-title" }, fB = { class: "v4h-muted" }, pB = { class: "v4h-toolbar" }, mB = { class: "v4h-kv" }, hB = { class: "v4h-mono" }, gB = {
	class: "v4h-chips v4h-quick",
	role: "group",
	"aria-label": "Quick filters"
}, _B = { class: "v4h-resultbar" }, vB = { class: "v4h-muted" }, yB = { class: "v4h-tablewrap" }, bB = ["title"], xB = { class: "v4h-day" }, SB = ["title"], CB = ["title", "onClick"], wB = ["title", "onClick"], TB = { class: "v4h-mono" }, EB = {
	key: 1,
	class: "v4h-muted"
}, DB = {
	key: 1,
	class: "v4h-muted"
}, OB = ["title"], kB = { class: "v4h-empty" }, AB = { class: "v4h-drawer" }, jB = { class: "v4h-drawer-head" }, MB = { class: "v4h-panel" }, NB = { class: "v4h-fields v4h-row2" }, PB = { class: "v4h-panel" }, FB = { class: "v4h-chips v4h-wrap" }, IB = { class: "v4h-panel" }, LB = { class: "v4h-chips v4h-wrap" }, RB = { class: "v4h-actions" }, zB = {
	__name: "TrafficView",
	setup(e) {
		let t = oO.traffic, n = /* @__PURE__ */ N(t.query), r = /* @__PURE__ */ N(1), i = /* @__PURE__ */ N([{
			key: "created_at",
			order: "desc"
		}]), a = /* @__PURE__ */ N([]), o = /* @__PURE__ */ N(0), s = /* @__PURE__ */ N(0), c = /* @__PURE__ */ N(!1), l = /* @__PURE__ */ N(!1), u = /* @__PURE__ */ N(""), d = /* @__PURE__ */ N(""), f = /* @__PURE__ */ N(""), p = /* @__PURE__ */ N(0), m = /* @__PURE__ */ N([]), h = /* @__PURE__ */ N(null), g = /* @__PURE__ */ N("packets"), _ = /* @__PURE__ */ N(!1), v = /* @__PURE__ */ N(!1), y = /* @__PURE__ */ N(""), b, x, S, C, w = 0, T = 0, E = !1, D = X(() => kF(n.value)), ee = X(() => D.value.source || t.source), te = X(() => ee.value === "packets"), ne = X(() => oF.find((e) => e.value === ee.value)), O = X(() => AF(n.value)), re = {
			packets: "secondary",
			mitm: "primary",
			flows: "info",
			http: "warning"
		}, k = [
			"created_at",
			"protocol",
			"source",
			"destination",
			"length"
		], ie = [
			{
				title: "Time",
				key: "created_at",
				width: 124
			},
			{
				title: "Type",
				key: "kind",
				width: 84
			},
			{
				title: "Protocol",
				key: "protocol",
				width: 108
			},
			{
				title: "Host",
				key: "host",
				width: 190
			},
			{
				title: "Source",
				key: "source",
				width: 170
			},
			{
				title: "Destination",
				key: "destination",
				width: 200
			},
			{
				title: "Size",
				key: "length",
				width: 92,
				align: "end"
			},
			{
				title: "Status",
				key: "status",
				width: 88
			},
			{
				title: "State",
				key: "state",
				width: 130
			},
			{
				title: "Info",
				key: "summary",
				sortable: !1
			}
		], ae = X(() => ie.filter((e) => t.columns.includes(e.key)).map((e) => ({
			...e,
			sortable: e.sortable === !1 ? !1 : !te.value || k.includes(e.key)
		}))), oe = X(() => m.value.length ? a.value.filter((e) => m.value.includes(e.uid)) : a.value), se = X(() => oe.value.findIndex((e) => e.uid === h.value?.uid)), ce = X(() => !_.value && (se.value > 0 || !m.value.length && r.value > 1)), le = X(() => !_.value && (se.value >= 0 && se.value < oe.value.length - 1 || !m.value.length && r.value * t.pageSize < o.value)), ue = X(() => cO.inspection?.coverage?.counts || {}), de = [
			{
				id: "matching",
				title: "Matching",
				value: () => o.value.toLocaleString(),
				sub: () => SF(s.value),
				query: "",
				color: "primary"
			},
			{
				id: "stored",
				title: "Packets stored",
				value: () => (cO.packets?.total ?? 0).toLocaleString(),
				sub: () => SF(cO.packets?.totalBytes),
				query: "in:packets",
				color: "secondary"
			},
			{
				id: "decrypted",
				title: "Decrypted TLS",
				value: () => (ue.value.tlsDecrypted ?? 0).toLocaleString(),
				sub: () => "MITM opened",
				query: "in:mitm state:decrypted",
				color: "success"
			},
			{
				id: "encrypted",
				title: "Encrypted pass-through",
				value: () => (ue.value.tlsEncrypted ?? 0).toLocaleString(),
				sub: () => "scope / bypass / TLS 1.2",
				query: "in:flows state:encrypted",
				color: "info"
			},
			{
				id: "failed",
				title: "Failed",
				value: () => (ue.value.failed ?? 0).toLocaleString(),
				sub: () => "connect / TLS errors",
				query: "in:flows state:failed",
				color: "error"
			},
			{
				id: "rawTcp",
				title: "Raw TCP",
				value: () => (ue.value.rawTcp ?? 0).toLocaleString(),
				sub: () => "not TLS",
				query: "in:flows",
				color: "warning"
			}
		], fe = [
			[
				"DNS",
				"proto",
				"dns"
			],
			[
				"TLS",
				"proto",
				"tls"
			],
			[
				"TCP",
				"proto",
				"tcp"
			],
			[
				"ICMP",
				"proto",
				"icmp"
			],
			[
				"Opened",
				"state",
				"opened"
			],
			[
				"Failed",
				"state",
				"failed"
			],
			[
				"HTTP ≥ 400",
				"status",
				">=400"
			],
			[
				"Last 15 min",
				"last",
				"15m"
			],
			[
				"Last hour",
				"last",
				"1h"
			],
			[
				"Last 24 h",
				"last",
				"24h"
			]
		], pe = [
			["proto:dns,tls", "protocol or HTTP method"],
			["ip:10.77.0.2", "either address"],
			["src:/dst:", "exact source / destination IP"],
			["port:443", "either port"],
			["host:example.com", "domain or URL part"],
			["size:>500  size:100-900", "bytes (max 65535)"],
			["status:404  status:>=400  status:5xx", "HTTP status"],
			["state:opened|decrypted|encrypted|failed|success", "inspection outcome"],
			["last:15m  last:2h  last:1d", "time window"],
			["in:packets|mitm|flows|http", "one source"],
			["-proto:dns  -ip:1.2.3.4  -port:53  -host:x.com  -status:5xx  -word", "exclude (prefix with a minus)"],
			["any other word", "free text search"]
		], A = (e) => /dns|get|success|decrypted/i.test(e || "") ? "success" : /tls|encrypted/i.test(e || "") ? "secondary" : /error|fail|4\d\d|5\d\d/i.test(e || "") ? "error" : "primary", me = ({ item: e }) => ({
			class: [
				"v4h-row",
				"type-" + e.src,
				{ "selected-record": h.value?.uid === e.uid }
			],
			tabindex: 0,
			"aria-label": "Inspect record " + e.id,
			onKeydown: (t) => {
				t.key === "Enter" && _e(e);
			}
		});
		async function he(e, t, n) {
			if (e === "packets") {
				let e = await YD("/api/packets?" + _F(t, 1, 200, [{
					key: "created_at",
					order: "desc"
				}]), void 0, n);
				return {
					rows: e.rows.map((e) => pF(e, "packets")),
					message: e.message
				};
			}
			return { rows: yF((await YD("/api/" + {
				mitm: "mitm-requests",
				flows: "flows",
				http: "requests"
			}[e], void 0, n)).rows.map((t) => pF(t, e)), t) };
		}
		async function ge({ quiet: e = !1 } = {}) {
			if (document.hidden) return;
			let n = performance.now(), l = ++w, h = D.value.filters;
			S?.abort(), S = new AbortController(), E = !0, c.value = !e, u.value = d.value = "";
			try {
				let e, c, u;
				if (te.value) {
					if (h.status || h.state !== "all") {
						a.value = [], o.value = s.value = 0, y.value = "", d.value = "Raw packets have no HTTP status or TLS inspection outcome. Select MITM HTTP, TCP / TLS or Recent mix for these filters.";
						return;
					}
					let n = await YD("/api/packets?" + _F(h, r.value, t.pageSize, i.value), void 0, S.signal);
					if (typeof n.total != "number") throw Error("Restart the panel once to load the updated history/filter API.");
					if (l !== w) return;
					e = n.rows.map((e) => pF(e, "packets")), c = n.total, u = n.totalBytes || 0, d.value = n.message || "";
				} else {
					let n = (ee.value === "all" ? [
						"packets",
						"mitm",
						"flows",
						"http"
					] : [ee.value]).filter((e) => e !== "packets" || ee.value !== "all" || !(h.status || h.state !== "all")), a = await Promise.allSettled(n.map((e) => he(e, h, S.signal)));
					if (l !== w) return;
					let o = a.filter((e) => e.status === "rejected" && e.reason?.name !== "AbortError");
					if (o.length === a.length && o.length) throw o[0].reason;
					o.length && (d.value = `${o.length} source(s) unavailable: ${o.map((e) => e.reason.message).join("; ")}`);
					let s = bF(a.flatMap((e) => e.status === "fulfilled" ? e.value.rows : []), i.value);
					c = s.length, u = s.reduce((e, t) => e + t.length, 0), e = s.slice((r.value - 1) * t.pageSize, r.value * t.pageSize), d.value ||= a.map((e) => e.status === "fulfilled" && e.value.message).find(Boolean) || "";
				}
				let g = ee.value + JSON.stringify(e);
				if (g !== y.value && (a.value = e, y.value = g), o.value = c, s.value = u, r.value > 1 && c && !e.length) {
					r.value = Math.ceil(c / t.pageSize);
					return;
				}
				f.value = (/* @__PURE__ */ new Date()).toLocaleTimeString(), p.value = Math.round(performance.now() - n);
				let _ = m.value.filter((e) => a.value.some((t) => t.uid === e));
				_.length !== m.value.length && (m.value = _);
			} catch (e) {
				e.name !== "AbortError" && l === w && (u.value = e.message, a.value = [], o.value = s.value = 0, y.value = "");
			} finally {
				l === w && (c.value = !1, E = !1);
			}
		}
		async function _e(e) {
			l.value = !0;
			let t = ++T;
			C?.abort(), C = new AbortController(), _.value = !0, h.value = null, g.value = e.src;
			try {
				let n = await YD(`/api/${{
					packets: "packets",
					http: "requests",
					mitm: "mitm-requests",
					flows: "flows"
				}[e.src]}/${e.id}`, void 0, C.signal);
				t === T && (h.value = {
					...n,
					uid: e.uid
				}, await Zn());
			} catch (e) {
				e.name !== "AbortError" && (u.value = e.message);
			} finally {
				t === T && (_.value = !1);
			}
		}
		function ve() {
			++T, C?.abort(), h.value = null, _.value = !1;
		}
		async function ye(e) {
			let n = se.value + e;
			if (n >= 0 && n < oe.value.length) return _e(oe.value[n]);
			if (m.value.length || e < 0 && r.value <= 1 || e > 0 && r.value * t.pageSize >= o.value) return;
			r.value += e, await Zn(), clearTimeout(x), await ge();
			let i = e > 0 ? a.value[0] : a.value.at(-1);
			i && await _e(i);
		}
		let be = (e) => {
			n.value = e;
		}, xe = ([, e, t]) => NF(n.value, e, t), Se = ([, e, t]) => be(PF(n.value, e, t));
		function Ce(e) {
			be(MF(n.value, "in", "")), t.source = e;
		}
		function we(e, t) {
			e.src === "packets" ? be(MF(n.value, "ip", t === "source" ? e.src_ip : e.dst_ip)) : t === "destination" && e.destination !== "—" ? be(MF(n.value, "host", e.destination)) : e.client && be(MF(n.value, "ip", e.client));
		}
		let Te = (e) => {
			e.source && (t.source = e.source), be(e.query);
		};
		function Ee(e) {
			t.columns = t.columns.includes(e) ? t.columns.length > 1 ? t.columns.filter((t) => t !== e) : t.columns : [...t.columns, e];
		}
		function De(e) {
			t.cards = t.cards.includes(e) ? t.cards.filter((t) => t !== e) : [...t.cards, e];
		}
		function Oe(e, t, n) {
			let r = URL.createObjectURL(new Blob([e], { type: t === "csv" ? "text/csv;charset=utf-8" : "application/json" })), i = document.createElement("a");
			i.href = r, i.download = `${n}.${t}`, i.click(), setTimeout(() => URL.revokeObjectURL(r), 1e3);
		}
		let ke = (e) => Oe(e === "csv" ? xF(oe.value) : JSON.stringify({
			source: ee.value,
			query: n.value,
			exportedAt: (/* @__PURE__ */ new Date()).toISOString(),
			scope: "current page metadata",
			rows: oe.value
		}, null, 2), e, `traffic-${ee.value}-${Date.now()}`), Ae = () => Oe(JSON.stringify({
			source: g.value,
			note: "Retained data only; absent bytes cannot be recovered from history.",
			record: h.value
		}, null, 2), "json", `record-${g.value}-${h.value.id}`);
		function je() {
			clearInterval(b), t.refreshMs && (b = setInterval(() => {
				document.hidden || l.value || E || ge({ quiet: !0 });
			}, t.refreshMs));
		}
		function Me(e) {
			if (!(!h.value || /INPUT|TEXTAREA|SELECT/.test(e.target.tagName) || e.target.closest("[role=\"combobox\"]"))) {
				if (e.key === "Escape") ve();
				else if (e.altKey && ["ArrowLeft", "ArrowRight"].includes(e.key)) {
					e.preventDefault();
					let t = e.key === "ArrowLeft" ? -1 : 1;
					(t < 0 ? ce.value : le.value) && ye(t);
				}
			}
		}
		function Ne() {
			let e = $D.value;
			e && ($D.value = null, t.source = e.source, be(e.query));
		}
		z(n, (e) => {
			t.query = e, ve(), r.value = 1, m.value = [], clearTimeout(x), x = setTimeout(ge, 220);
		}), z(ee, () => {
			ve(), a.value = [], y.value = "", m.value = [], r.value = 1, clearTimeout(x), x = setTimeout(ge, 30);
		}), z([
			r,
			() => t.pageSize,
			i
		], () => {
			clearTimeout(x), x = setTimeout(ge, 30);
		}, { deep: !0 }), z(() => t.pageSize, () => {
			r.value = 1;
		}), z(() => t.refreshMs, je), z($D, Ne), Qi(() => {
			Ne(), je(), ge(), window.addEventListener("keydown", Me), document.addEventListener("visibilitychange", Pe);
		});
		function Pe() {
			!document.hidden && !l.value && ge({ quiet: !0 });
		}
		return na(() => {
			clearInterval(b), clearTimeout(x), S?.abort(), C?.abort(), window.removeEventListener("keydown", Me), document.removeEventListener("visibilitychange", Pe);
		}), (e, y) => {
			let b = B("v-text-field"), S = B("v-icon"), C = B("v-btn"), w = B("v-card-text"), T = B("v-card"), E = B("v-menu"), te = B("v-btn-toggle"), k = B("v-checkbox-btn"), ue = B("v-list-item"), he = B("v-list"), Oe = B("v-chip"), je = B("v-alert"), Me = B("v-data-table-server"), Ne = B("v-select"), Pe = B("v-switch"), Fe = B("v-navigation-drawer");
			return H(), U("div", cB, [
				F(t).cards.length ? (H(), U("div", lB, [(H(!0), U(V, null, ma(de.filter((e) => F(t).cards.includes(e.id)), (e) => (H(), U("button", {
					key: e.id,
					type: "button",
					class: j(["v4h-stat", "tone-" + e.color]),
					onClick: (t) => Te(e)
				}, [
					G("span", dB, M(e.title), 1),
					G("strong", null, M(e.value()), 1),
					G("span", fB, M(e.sub()), 1)
				], 10, uB))), 128))])) : J("", !0),
				G("div", pB, [
					K(b, {
						modelValue: n.value,
						"onUpdate:modelValue": y[0] ||= (e) => n.value = e,
						class: "v4h-query",
						placeholder: "Search or query: proto:dns ip:10.77.0.2 port:443 host:example.com size:>500 state:failed last:15m",
						"prepend-inner-icon": F(OD),
						clearable: "",
						"hide-details": "",
						spellcheck: "false",
						"aria-label": "Traffic query",
						onKeyup: y[1] ||= pu(() => {
							e.clearTimeout(F(x)), ge();
						}, ["enter"])
					}, null, 8, ["modelValue", "prepend-inner-icon"]),
					K(E, {
						"close-on-content-click": !1,
						location: "bottom end"
					}, {
						activator: R(({ props: e }) => [K(C, Y(e, {
							icon: "",
							variant: "text",
							"aria-label": "Query syntax"
						}), {
							default: R(() => [K(S, { icon: F(TD) }, null, 8, ["icon"])]),
							_: 1
						}, 16)]),
						default: R(() => [K(T, {
							class: "v4h-syntax",
							title: "Query syntax"
						}, {
							default: R(() => [K(w, null, {
								default: R(() => [G("dl", mB, [(H(), U(V, null, ma(pe, ([e, t]) => (H(), U(V, { key: e }, [G("dt", hB, M(e), 1), G("dd", null, M(t), 1)], 64))), 64))]), y[23] ||= G("p", { class: "v4h-muted" }, "Tokens combine with AND. Click cells, cards and quick filters to write them for you.", -1)]),
								_: 1
							})]),
							_: 1
						})]),
						_: 1
					}),
					K(te, {
						"model-value": ee.value,
						mandatory: "",
						density: "compact",
						variant: "outlined",
						divided: "",
						color: "primary",
						"aria-label": "Traffic source",
						"onUpdate:modelValue": Ce
					}, {
						default: R(() => [(H(!0), U(V, null, ma(F(oF), (e) => (H(), W(C, {
							key: e.value,
							value: e.value,
							size: "small"
						}, {
							default: R(() => [q(M(e.title), 1)]),
							_: 2
						}, 1032, ["value"]))), 128))]),
						_: 1
					}, 8, ["model-value"]),
					K(C, {
						"prepend-icon": l.value ? F(ID) : F(PD),
						color: l.value ? "warning" : void 0,
						onClick: y[2] ||= (e) => l.value = !l.value
					}, {
						default: R(() => [q(M(l.value ? "Resume" : "Pause"), 1)]),
						_: 1
					}, 8, ["prepend-icon", "color"]),
					K(C, {
						icon: "",
						variant: "text",
						loading: c.value,
						"aria-label": "Refresh",
						onClick: ge
					}, {
						default: R(() => [K(S, { icon: F(LD) }, null, 8, ["icon"])]),
						_: 1
					}, 8, ["loading"]),
					K(E, { "close-on-content-click": !1 }, {
						activator: R(({ props: e }) => [K(C, Y(e, {
							icon: "",
							variant: "text",
							"aria-label": "Columns"
						}), {
							default: R(() => [K(S, { icon: F(WD) }, null, 8, ["icon"])]),
							_: 1
						}, 16)]),
						default: R(() => [K(he, { density: "compact" }, {
							default: R(() => [(H(), U(V, null, ma(ie, (e) => K(ue, {
								key: e.key,
								title: e.title,
								onClick: (t) => Ee(e.key)
							}, {
								prepend: R(() => [K(k, {
									"model-value": F(t).columns.includes(e.key),
									"aria-label": e.title + " column"
								}, null, 8, ["model-value", "aria-label"])]),
								_: 2
							}, 1032, ["title", "onClick"])), 64))]),
							_: 1
						})]),
						_: 1
					}),
					K(E, null, {
						activator: R(({ props: e }) => [K(C, Y(e, {
							icon: "",
							variant: "text",
							disabled: !oe.value.length,
							"aria-label": "Export"
						}), {
							default: R(() => [K(S, { icon: F(xD) }, null, 8, ["icon"])]),
							_: 1
						}, 16, ["disabled"])]),
						default: R(() => [K(he, { density: "compact" }, {
							default: R(() => [K(ue, {
								title: `Export ${m.value.length ? m.value.length + " selected" : "page"} · JSON`,
								onClick: y[3] ||= (e) => ke("json")
							}, null, 8, ["title"]), K(ue, {
								title: `Export ${m.value.length ? m.value.length + " selected" : "page"} · CSV`,
								onClick: y[4] ||= (e) => ke("csv")
							}, null, 8, ["title"])]),
							_: 1
						})]),
						_: 1
					}),
					K(C, {
						color: "primary",
						"prepend-icon": F(qD),
						onClick: y[5] ||= (e) => v.value = !0
					}, {
						default: R(() => [...y[24] ||= [q("Configure", -1)]]),
						_: 1
					}, 8, ["prepend-icon"])
				]),
				G("div", gB, [
					ee.value === "all" ? (H(), W(C, {
						key: 0,
						size: "x-small",
						variant: "outlined",
						onClick: y[6] ||= (e) => Ce("packets")
					}, {
						default: R(() => [...y[25] ||= [q("Full packet history", -1)]]),
						_: 1
					})) : J("", !0),
					(H(), U(V, null, ma(fe, (e) => K(Oe, {
						key: e[0],
						size: "small",
						variant: xe(e) ? "flat" : "tonal",
						color: xe(e) ? "primary" : void 0,
						onClick: (t) => Se(e)
					}, {
						default: R(() => [q(M(e[0]), 1)]),
						_: 2
					}, 1032, [
						"variant",
						"color",
						"onClick"
					])), 64)),
					(H(!0), U(V, null, ma(O.value, (e) => (H(), W(Oe, {
						key: e.raw,
						size: "small",
						closable: "",
						color: "primary",
						variant: "outlined",
						"onClick:close": (t) => be(F(jF)(n.value, e.raw))
					}, {
						default: R(() => [q(M(e.neg ? "not " : "") + M(e.key) + ": " + M(e.value), 1)]),
						_: 2
					}, 1032, ["onClick:close"]))), 128)),
					n.value ? (H(), W(C, {
						key: 1,
						size: "x-small",
						variant: "text",
						onClick: y[7] ||= (e) => be("")
					}, {
						default: R(() => [...y[26] ||= [q("Clear", -1)]]),
						_: 1
					})) : J("", !0)
				]),
				(H(!0), U(V, null, ma(D.value.issues, (e) => (H(), W(je, {
					key: e,
					type: "warning",
					variant: "tonal",
					density: "compact",
					class: "v4h-issue"
				}, {
					default: R(() => [q(M(e), 1)]),
					_: 2
				}, 1024))), 128)),
				u.value ? (H(), W(je, {
					key: 1,
					type: "error",
					variant: "tonal",
					density: "compact",
					class: "v4h-issue",
					role: "alert"
				}, {
					default: R(() => [q(M(u.value), 1)]),
					_: 1
				})) : d.value ? (H(), W(je, {
					key: 2,
					type: "info",
					variant: "tonal",
					density: "compact",
					class: "v4h-issue"
				}, {
					default: R(() => [q(M(d.value), 1)]),
					_: 1
				})) : J("", !0),
				G("div", _B, [
					G("span", { class: j(["v4h-live", { paused: l.value }]) }, null, 2),
					G("strong", null, M(o.value.toLocaleString()), 1),
					y[27] ||= q(" records", -1),
					y[28] ||= G("span", { class: "v4h-sep" }, "/", -1),
					G("strong", null, M(F(SF)(s.value)), 1),
					G("span", vB, M(ne.value.hint) + " " + M(f.value ? `Updated ${f.value} · ${p.value} ms` : "") + M(l.value ? " · paused (capture continues)" : ""), 1)
				]),
				G("div", { class: j(["v4h-split", {
					"with-detail": h.value || _.value,
					wide: F(t).wide && (h.value || _.value)
				}]) }, [G("div", yB, [K(Me, {
					modelValue: m.value,
					"onUpdate:modelValue": y[9] ||= (e) => m.value = e,
					page: r.value,
					"onUpdate:page": y[10] ||= (e) => r.value = e,
					"items-per-page": F(t).pageSize,
					"onUpdate:itemsPerPage": y[11] ||= (e) => F(t).pageSize = e,
					"sort-by": i.value,
					"onUpdate:sortBy": y[12] ||= (e) => i.value = e,
					headers: ae.value,
					items: a.value,
					"items-length": o.value,
					loading: c.value,
					"items-per-page-options": [
						25,
						50,
						100,
						200
					],
					density: F(t).density,
					"show-select": "",
					"select-strategy": "page",
					"item-value": "uid",
					hover: "",
					"fixed-header": "",
					height: "calc(100vh - 360px)",
					"row-props": me,
					"onClick:row": y[13] ||= (e, { item: t }) => _e(t)
				}, {
					"item.created_at": R(({ item: e }) => [G("span", {
						class: "v4h-time",
						title: e.dateLabel
					}, M(e.clock), 9, bB), G("span", xB, M(e.day), 1)]),
					"item.kind": R(({ item: e }) => [K(Oe, {
						size: "x-small",
						color: re[e.src],
						variant: "flat"
					}, {
						default: R(() => [q(M(e.kind), 1)]),
						_: 2
					}, 1032, ["color"])]),
					"item.protocol": R(({ item: e }) => [K(Oe, {
						size: "x-small",
						variant: "tonal",
						color: A(e.protocol)
					}, {
						default: R(() => [q(M(e.protocol?.toUpperCase()), 1)]),
						_: 2
					}, 1032, ["color"])]),
					"item.host": R(({ item: e }) => [G("span", {
						class: "v4h-mono",
						title: e.host
					}, M(e.host || "—"), 9, SB)]),
					"item.source": R(({ item: e }) => [G("button", {
						type: "button",
						class: "v4h-link v4h-mono",
						title: "Filter " + e.source,
						onClick: du((t) => we(e, "source"), ["stop"])
					}, M(e.source), 9, CB)]),
					"item.destination": R(({ item: e }) => [G("button", {
						type: "button",
						class: "v4h-link v4h-mono",
						title: "Filter " + e.destination,
						onClick: du((t) => we(e, "destination"), ["stop"])
					}, M(e.destination), 9, wB)]),
					"item.length": R(({ item: e }) => [G("span", TB, M(F(SF)(e.length)), 1)]),
					"item.status": R(({ item: e }) => [e.status ? (H(), W(Oe, {
						key: 0,
						size: "x-small",
						variant: "tonal",
						color: e.status >= 400 ? "error" : "success"
					}, {
						default: R(() => [q(M(e.status), 1)]),
						_: 2
					}, 1032, ["color"])) : (H(), U("span", EB, "—"))]),
					"item.state": R(({ item: e }) => [e.state ? (H(), W(Oe, {
						key: 0,
						size: "x-small",
						variant: "tonal",
						color: A(e.state)
					}, {
						default: R(() => [q(M(e.state), 1)]),
						_: 2
					}, 1032, ["color"])) : (H(), U("span", DB, "—"))]),
					"item.summary": R(({ item: e }) => [G("span", {
						class: "v4h-summary",
						title: e.summary
					}, M(e.summary), 9, OB)]),
					"no-data": R(() => [G("div", kB, [
						G("strong", null, M(n.value ? "No traffic matches this query." : "No traffic records yet."), 1),
						y[30] ||= G("p", null, "Start the listener on the map and connect a client. Raw packets appear as soon as capture writes them; decoded HTTP needs the MITM scope.", -1),
						n.value ? (H(), W(C, {
							key: 0,
							size: "small",
							onClick: y[8] ||= (e) => be("")
						}, {
							default: R(() => [...y[29] ||= [q("Clear query", -1)]]),
							_: 1
						})) : J("", !0)
					])]),
					_: 1
				}, 8, [
					"modelValue",
					"page",
					"items-per-page",
					"sort-by",
					"headers",
					"items",
					"items-length",
					"loading",
					"density"
				])]), h.value || _.value ? (H(), W(sB, {
					key: 0,
					record: h.value,
					busy: _.value,
					src: g.value,
					wide: F(t).wide,
					"can-prev": ce.value,
					"can-next": le.value,
					position: `${m.value.length ? "Selection" : "Page " + r.value} · ${Math.max(0, se.value + 1)} / ${oe.value.length}`,
					onClose: ve,
					onStep: ye,
					onWide: y[14] ||= (e) => F(t).wide = !F(t).wide,
					onDownload: Ae
				}, null, 8, [
					"record",
					"busy",
					"src",
					"wide",
					"can-prev",
					"can-next",
					"position"
				])) : J("", !0)], 2),
				K(Fe, {
					modelValue: v.value,
					"onUpdate:modelValue": y[22] ||= (e) => v.value = e,
					location: "right",
					temporary: "",
					width: "520",
					class: "v4h-side"
				}, {
					default: R(() => [G("div", AB, [
						G("header", jB, [y[32] ||= G("div", { class: "v4h-grow" }, [G("h2", null, "Configure traffic"), G("div", { class: "v4h-muted" }, "Table settings stay in this browser · server settings apply immediately")], -1), K(C, {
							variant: "text",
							onClick: y[15] ||= (e) => v.value = !1
						}, {
							default: R(() => [...y[31] ||= [q("Close", -1)]]),
							_: 1
						})]),
						G("section", MB, [
							y[33] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Table")], -1),
							G("div", NB, [
								K(Ne, {
									modelValue: F(t).density,
									"onUpdate:modelValue": y[16] ||= (e) => F(t).density = e,
									label: "Row density",
									items: [
										{
											title: "Compact",
											value: "compact"
										},
										{
											title: "Default",
											value: "default"
										},
										{
											title: "Comfortable",
											value: "comfortable"
										}
									]
								}, null, 8, ["modelValue"]),
								K(Ne, {
									modelValue: F(t).pageSize,
									"onUpdate:modelValue": y[17] ||= (e) => F(t).pageSize = e,
									label: "Rows per page",
									items: [
										25,
										50,
										100,
										200
									]
								}, null, 8, ["modelValue"]),
								K(Ne, {
									modelValue: F(t).refreshMs,
									"onUpdate:modelValue": y[18] ||= (e) => F(t).refreshMs = e,
									label: "Live refresh",
									items: [
										{
											title: "Off",
											value: 0
										},
										{
											title: "1 s",
											value: 1e3
										},
										{
											title: "2.5 s",
											value: 2500
										},
										{
											title: "5 s",
											value: 5e3
										},
										{
											title: "10 s",
											value: 1e4
										}
									]
								}, null, 8, ["modelValue"]),
								K(Ne, {
									modelValue: F(t).source,
									"onUpdate:modelValue": y[19] ||= (e) => F(t).source = e,
									label: "Default source",
									items: F(oF).map((e) => ({
										title: e.title,
										value: e.value
									}))
								}, null, 8, ["modelValue", "items"])
							]),
							K(Pe, {
								modelValue: F(t).wide,
								"onUpdate:modelValue": y[20] ||= (e) => F(t).wide = e,
								label: "Detail takes the full width",
								color: "primary",
								inset: "",
								"hide-details": ""
							}, null, 8, ["modelValue"])
						]),
						G("section", PB, [y[34] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Columns")], -1), G("div", FB, [(H(), U(V, null, ma(ie, (e) => K(Oe, {
							key: e.key,
							variant: F(t).columns.includes(e.key) ? "flat" : "tonal",
							color: F(t).columns.includes(e.key) ? "primary" : void 0,
							onClick: (t) => Ee(e.key)
						}, {
							default: R(() => [q(M(e.title), 1)]),
							_: 2
						}, 1032, [
							"variant",
							"color",
							"onClick"
						])), 64))])]),
						G("section", IB, [y[35] ||= G("div", { class: "v4h-panel-head" }, [G("h3", null, "Summary cards")], -1), G("div", LB, [(H(), U(V, null, ma(de, (e) => K(Oe, {
							key: e.id,
							variant: F(t).cards.includes(e.id) ? "flat" : "tonal",
							color: F(t).cards.includes(e.id) ? "primary" : void 0,
							onClick: (t) => De(e.id)
						}, {
							default: R(() => [q(M(e.title), 1)]),
							_: 2
						}, 1032, [
							"variant",
							"color",
							"onClick"
						])), 64))])]),
						K(sI),
						K(aF, {
							group: "mitm",
							fields: [
								"domains",
								"all_domains",
								"bypass_domains",
								"all_tcp",
								"retain_bodies",
								"body_limit",
								"record_limit"
							],
							title: "What gets opened (MITM scope & retention)"
						}),
						K(aF, {
							group: "web",
							fields: [
								"request_limit",
								"body_limit",
								"packets_quota_mb"
							],
							title: "Proxy retention & packet database"
						}),
						G("div", RB, [K(C, {
							variant: "text",
							onClick: y[21] ||= (e) => {
								F(sO)("traffic"), n.value = "";
							}
						}, {
							default: R(() => [...y[36] ||= [q("Reset table preferences", -1)]]),
							_: 1
						})])
					])]),
					_: 1
				}, 8, ["modelValue"])
			]);
		};
	}
}, BB = {
	class: "v4h-path",
	"aria-label": "Live traffic path"
}, VB = { class: "v4h-path-stages" }, HB = ["title"], UB = { class: "v4h-path-message" }, WB = {
	__name: "TrafficHealth",
	setup(e) {
		let t = X(() => LP(cO, cO.now));
		return (e, n) => {
			let r = B("v-btn");
			return H(), U("section", BB, [G("div", VB, [(H(!0), U(V, null, ma(t.value.stages, (e) => (H(), U("span", {
				key: e.label,
				title: e.note
			}, [G("i", { class: j(["v4h-dot", e.status]) }, null, 2), q(M(e.label), 1)], 8, HB))), 128))]), G("div", UB, [G("span", null, M(t.value.message), 1), K(r, {
				size: "x-small",
				variant: "text",
				onClick: n[0] ||= (e) => F(tO)(t.value.node)
			}, {
				default: R(() => [q("Check node " + M(t.value.node), 1)]),
				_: 1
			})])]);
		};
	}
}, GB = ["title"], KB = { class: "v4h-notes" }, qB = {
	key: 3,
	class: "mt-3"
}, JB = {
	__name: "UpdateControl",
	setup(e) {
		let t = /* @__PURE__ */ N(null), n = /* @__PURE__ */ N(!1), r = /* @__PURE__ */ N(""), i = /* @__PURE__ */ N(""), a = /* @__PURE__ */ N(!1), o = {
			downloading: "Downloading and verifying the package…",
			stopping: "Stopping VPN and MITM…",
			installing: "Installing with apt…",
			restarting: "Restarting the panel with the new version…"
		}, s = null;
		async function c(e = !1) {
			try {
				t.value = await YD(`/api/manage/update${e ? "?refresh=1" : ""}`);
			} catch {}
		}
		let l = X(() => t.value?.current ? t.value.current === "dev" ? "dev" : `v${t.value.current}` : ""), u = X(() => t.value?.available ? `v${t.value.latest}` : "");
		async function d() {
			let e = t.value.latest;
			a.value = !0, i.value = "", r.value = o.downloading;
			try {
				await YD("/api/manage/update", {
					confirm: "install",
					version: e
				});
			} catch (e) {
				a.value = !1, i.value = e.message;
				return;
			}
			let s = Date.now() + 6e5, c = async () => {
				try {
					let s = await YD("/api/manage/update");
					if (s.current === e) {
						t.value = s, a.value = !1, n.value = !1, ZD(`Updated to v${e}. Services that were running are starting again.`, "success");
						return;
					}
					if (s.job?.state === "failed") {
						a.value = !1, i.value = s.job.error;
						return;
					}
					r.value = o[s.job?.state] || r.value;
				} catch {
					r.value = o.restarting;
				}
				Date.now() < s ? setTimeout(c, 2e3) : (a.value = !1, i.value = "The panel did not come back in time; check the terminal where it runs.");
			};
			setTimeout(c, 1500);
		}
		return Qi(() => {
			c(), s = setInterval(() => c(), 18e5);
		}), na(() => clearInterval(s)), (e, o) => {
			let s = B("v-btn"), c = B("v-alert"), f = B("v-progress-linear"), p = B("v-card-text"), m = B("v-spacer"), h = B("v-card-actions"), g = B("v-card"), _ = B("v-dialog");
			return H(), U(V, null, [
				l.value ? (H(), U("span", {
					key: 0,
					class: "v4h-pill",
					title: t.value?.error ? `Update check failed: ${t.value.error}` : `Latest release: ${t.value?.latest ? "v" + t.value.latest : "unknown"}`
				}, M(l.value), 9, GB)) : J("", !0),
				u.value ? (H(), W(s, {
					key: 1,
					size: "small",
					color: "primary",
					variant: "flat",
					class: "v4h-update",
					"prepend-icon": F(fD),
					onClick: o[0] ||= (e) => {
						n.value = !0, i.value = "";
					}
				}, {
					default: R(() => [q("Update to " + M(u.value), 1)]),
					_: 1
				}, 8, ["prepend-icon"])) : J("", !0),
				K(_, {
					modelValue: n.value,
					"onUpdate:modelValue": o[2] ||= (e) => n.value = e,
					"max-width": "620",
					persistent: a.value
				}, {
					default: R(() => [K(g, {
						title: `Vpn4Hound ${u.value}`,
						subtitle: `Installed: ${l.value}`
					}, {
						default: R(() => [K(p, null, {
							default: R(() => [
								G("pre", KB, M(t.value?.notes || "No release notes."), 1),
								t.value?.installable ? (H(), W(c, {
									key: 0,
									type: "warning",
									variant: "tonal",
									density: "compact",
									class: "mt-3"
								}, {
									default: R(() => [...o[3] ||= [q(" The panel downloads the package, checks its SHA-256, stops the VPN listener and MITM, installs it with apt and restarts itself on the same URL. Services that are running now start again; clients reconnect on their own. ", -1)]]),
									_: 1
								})) : (H(), W(c, {
									key: 1,
									type: "info",
									variant: "tonal",
									density: "compact",
									class: "mt-3"
								}, {
									default: R(() => [q(M(t.value?.reason || t.value?.error), 1)]),
									_: 1
								})),
								i.value ? (H(), W(c, {
									key: 2,
									type: "error",
									variant: "tonal",
									density: "compact",
									class: "mt-3"
								}, {
									default: R(() => [q(M(i.value), 1)]),
									_: 1
								})) : J("", !0),
								a.value ? (H(), U("div", qB, [K(f, {
									indeterminate: "",
									color: "primary",
									class: "mb-2"
								}), q(M(r.value), 1)])) : J("", !0)
							]),
							_: 1
						}), K(h, null, {
							default: R(() => [
								K(s, {
									href: t.value?.releaseUrl,
									target: "_blank",
									rel: "noopener noreferrer",
									"append-icon": F(MD),
									variant: "text"
								}, {
									default: R(() => [...o[4] ||= [q("Release page", -1)]]),
									_: 1
								}, 8, ["href", "append-icon"]),
								K(m),
								K(s, {
									variant: "text",
									disabled: a.value,
									onClick: o[1] ||= (e) => n.value = !1
								}, {
									default: R(() => [...o[5] ||= [q("Close", -1)]]),
									_: 1
								}, 8, ["disabled"]),
								t.value?.installable ? (H(), W(s, {
									key: 0,
									color: "primary",
									variant: "flat",
									loading: a.value,
									onClick: d
								}, {
									default: R(() => [...o[6] ||= [q("Install update", -1)]]),
									_: 1
								}, 8, ["loading"])) : J("", !0)
							]),
							_: 1
						})]),
						_: 1
					}, 8, ["title", "subtitle"])]),
					_: 1
				}, 8, ["modelValue", "persistent"])
			], 64);
		};
	}
}, YB = { class: "v4h-pills" }, XB = { class: "v4h-pill" }, ZB = { class: "v4h-pill" }, QB = { class: "v4h-pill" }, $B = ["title"], eV = "/icon.svg", tV = {
	__name: "App",
	setup(e) {
		let t = X(() => cO.state?.services?.vpn), n = X(() => _O("mitm")), r = X(() => (t.value?.peers || []).filter((e) => e.online).length), i = X(() => cO.state ? cO.state.initialized ? t.value.running || t.value.external ? ["Listener running", "on"] : ["Listener stopped", "off"] : ["Not initialized", "warn"] : ["Connecting…", "idle"]);
		async function a() {
			try {
				await YD("/api/auth/logout", {}), mO(), location.replace("/");
			} catch (e) {
				ZD(e.message, "error");
			}
		}
		return Qi(pO), na(mO), (e, t) => {
			let o = B("v-tab"), s = B("v-tabs"), c = B("v-spacer"), l = B("v-btn"), u = B("v-app-bar"), d = B("v-main"), f = B("v-snackbar"), p = B("v-app");
			return H(), W(p, { class: "v4h-app" }, {
				default: R(() => [
					K(u, {
						flat: "",
						class: "v4h-bar",
						height: "56"
					}, {
						default: R(() => [
							G("a", {
								class: "v4h-brand",
								href: "/",
								title: "Vpn4Hound Server"
							}, [G("img", {
								class: "v4h-logo",
								src: eV,
								alt: "",
								width: "32",
								height: "32"
							}), t[3] ||= G("span", { class: "v4h-brand-text" }, [q("V4H"), G("span", null, "SERVER")], -1)]),
							K(s, {
								modelValue: F(QD),
								"onUpdate:modelValue": t[0] ||= (e) => /* @__PURE__ */ dn(QD) ? QD.value = e : null,
								color: "primary",
								class: "v4h-tabs",
								"aria-label": "Views"
							}, {
								default: R(() => [K(o, {
									value: "map",
									"prepend-icon": F(wD)
								}, {
									default: R(() => [...t[4] ||= [q("Map", -1)]]),
									_: 1
								}, 8, ["prepend-icon"]), K(o, {
									value: "traffic",
									"prepend-icon": F(UD)
								}, {
									default: R(() => [...t[5] ||= [q("Traffic", -1)]]),
									_: 1
								}, 8, ["prepend-icon"])]),
								_: 1
							}, 8, ["modelValue"]),
							K(c),
							G("div", YB, [
								K(JB),
								G("span", XB, [G("i", { class: j(["v4h-dot", i.value[1]]) }, null, 2), q(M(i.value[0]), 1)]),
								G("span", ZB, [G("i", { class: j(["v4h-dot", n.value ? "on" : "off"]) }, null, 2), q("MITM " + M(n.value ? "on" : "off"), 1)]),
								G("span", QB, [G("i", { class: j(["v4h-dot", r.value ? "on" : "idle"]) }, null, 2), q(M(r.value) + " peer" + M(r.value === 1 ? "" : "s") + " online", 1)]),
								G("span", {
									class: "v4h-pill v4h-pill-wide",
									title: F(cO).state?.web?.limits
								}, M(F(cO).state?.web?.transport || "—"), 9, $B),
								K(l, {
									size: "small",
									variant: "text",
									"prepend-icon": F(DD),
									title: "End this session",
									onClick: a
								}, {
									default: R(() => [...t[6] ||= [q("Sign out", -1)]]),
									_: 1
								}, 8, ["prepend-icon"])
							])
						]),
						_: 1
					}),
					K(d, { class: "v4h-main" }, {
						default: R(() => [
							K(WB),
							_r(K(Nz, null, null, 512), [[Hc, F(QD) === "map"]]),
							F(QD) === "traffic" ? (H(), W(zB, { key: 0 })) : J("", !0)
						]),
						_: 1
					}),
					K(f, {
						modelValue: F(XD).show,
						"onUpdate:modelValue": t[2] ||= (e) => F(XD).show = e,
						color: F(XD).color,
						timeout: "6000",
						location: "bottom start",
						"multi-line": ""
					}, {
						actions: R(() => [K(l, {
							variant: "text",
							onClick: t[1] ||= (e) => F(XD).show = !1
						}, {
							default: R(() => [...t[7] ||= [q("Close", -1)]]),
							_: 1
						})]),
						default: R(() => [q(M(F(XD).text), 1)]),
						_: 1
					}, 8, ["modelValue", "color"])
				]),
				_: 1
			});
		};
	}
}, nV = A_({
	components: {
		VApp: N_,
		VAppBar: Lv,
		VMain: kE,
		VNavigationDrawer: VE,
		VSnackbar: KE,
		VBtn: ob,
		VBtnToggle: ay,
		VChip: rx,
		VCard: hw,
		VCardText: pw,
		VCardActions: ow,
		VDialog: iw,
		VSelect: nw,
		VTextField: wC,
		VTextarea: cD,
		VSwitch: XE,
		VSlider: Uw,
		VDataTableServer: gE,
		VMenu: lC,
		VList: $x,
		VListItem: Rx,
		VCheckboxBtn: Mb,
		VAlert: pb,
		VTabs: oD,
		VTab: $E,
		VExpansionPanels: DE,
		VExpansionPanel: wE,
		VIcon: sy,
		VProgressLinear: Cy,
		VSpacer: _E
	},
	icons: {
		defaultSet: "mdi",
		aliases: lD,
		sets: { mdi: uD }
	},
	theme: {
		defaultTheme: "v4hDark",
		cspNonce: document.querySelector("meta[name=\"csp-nonce\"]")?.content,
		themes: { v4hDark: {
			dark: !0,
			colors: {
				background: "#0a0f16",
				surface: "#111a25",
				"surface-variant": "#1a2634",
				primary: "#6cb2ff",
				secondary: "#19c9b2",
				info: "#78baf0",
				error: "#ff9d92",
				warning: "#f0c070",
				success: "#7ddba0"
			}
		} }
	},
	defaults: {
		VBtn: {
			rounded: "lg",
			variant: "tonal",
			size: "small"
		},
		VTextField: {
			variant: "outlined",
			density: "compact",
			hideDetails: "auto"
		},
		VTextarea: {
			variant: "outlined",
			density: "compact",
			hideDetails: "auto"
		},
		VSelect: {
			variant: "outlined",
			density: "compact",
			hideDetails: "auto"
		}
	}
});
xu(tV).use(nV).mount("#app");
