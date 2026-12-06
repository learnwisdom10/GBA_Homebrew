"""Compile Gemfall's integer-only Python subset to an ARM7TDMI GBA ROM."""
import ast, ctypes as C, ctypes.util, struct
from pathlib import Path
from assets import assets

root = Path(__file__).resolve().parent
source = (root / "game.py").read_text()
tree = ast.parse(source)
const = {}
funcs = {}
for n in tree.body:
    if isinstance(n, ast.Assign):
        const[n.targets[0].id] = ast.literal_eval(n.value)
    elif isinstance(n, ast.FunctionDef):
        funcs[n.name] = n


class Function:
    def __init__(self, n):
        self.lines = []
        self.count = 0
        args = [a.arg for a in n.args.args]
        self.lines.append("define i32 @" + n.name + "(" + ", ".join("i32 %in_" + x for x in args) + ') nounwind "no-jump-tables"="true" {')
        variables = sorted(set(args) | {x.id for x in ast.walk(n) if isinstance(x, ast.Name) and isinstance(x.ctx, ast.Store)})
        for x in variables:
            self.emit("%p_" + x + " = alloca i32")
        for x in args:
            self.emit("store i32 %in_" + x + ", ptr %p_" + x)
        self.block(n.body)
        self.emit("ret i32 0")
        self.lines.append("}")

    def new(self):
        self.count += 1
        return "v" + str(self.count)

    def emit(self, s):
        self.lines.append("  " + s)

    def val(self, s):
        v = "%" + self.new()
        self.emit(v + " = " + s)
        return v

    def expr(self, n):
        if isinstance(n, ast.Constant):
            return str(int(n.value))
        if isinstance(n, ast.Name):
            return str(const[n.id]) if n.id in const else self.val("load i32, ptr %p_" + n.id)
        if isinstance(n, ast.BinOp):
            op = {ast.Add: "add", ast.Sub: "sub", ast.Mult: "mul", ast.BitAnd: "and", ast.BitOr: "or", ast.BitXor: "xor", ast.LShift: "shl", ast.RShift: "ashr"}[type(n.op)]
            return self.val(f"{op} i32 {self.expr(n.left)}, {self.expr(n.right)}")
        if isinstance(n, ast.UnaryOp):
            return self.val("sub i32 0, " + self.expr(n.operand))
        if isinstance(n, ast.Compare):
            pred = {ast.Eq: "eq", ast.NotEq: "ne", ast.Lt: "slt", ast.Gt: "sgt", ast.LtE: "sle", ast.GtE: "sge"}[type(n.ops[0])]
            b = self.val(f"icmp {pred} i32 {self.expr(n.left)}, {self.expr(n.comparators[0])}")
            return self.val("zext i1 " + b + " to i32")
        if isinstance(n, ast.Call):
            fn = n.func.id
            a = [self.expr(x) for x in n.args]
            if fn in ("rb", "rh", "rw", "wb", "wh", "ww"):
                t = {"b": "i8", "h": "i16", "w": "i32"}[fn[1]]
                p = self.val("inttoptr i32 " + a[0] + " to ptr")
                if fn[0] == "r":
                    v = self.val(f"load volatile {t}, ptr {p}")
                    return v if t == "i32" else self.val(f"zext {t} {v} to i32")
                v = a[1] if t == "i32" else self.val("trunc i32 " + a[1] + " to " + t)
                self.emit(f"store volatile {t} {v}, ptr {p}")
                return "0"
            return self.val("call i32 @" + fn + "(" + ", ".join("i32 " + v for v in a) + ")")
        raise ValueError(ast.dump(n))

    def block(self, stmts):
        for s in stmts:
            if isinstance(s, ast.Assign):
                self.emit("store i32 " + self.expr(s.value) + ", ptr %p_" + s.targets[0].id)
            elif isinstance(s, ast.Expr):
                self.expr(s.value)
            elif isinstance(s, ast.Return):
                self.emit("ret i32 " + self.expr(s.value))
                self.lines.append(self.new() + ":")
            elif isinstance(s, (ast.If, ast.While)):
                test, body, other, end = [self.new() for _ in range(4)]
                self.emit("br label %" + test)
                self.lines.append(test + ":")
                cond = self.val("icmp ne i32 " + self.expr(s.test) + ", 0")
                self.emit(f"br i1 {cond}, label %{body}, label %{other}")
                self.lines.append(body + ":")
                self.block(s.body)
                self.emit("br label %" + (test if isinstance(s, ast.While) else end))
                self.lines.append(other + ":")
                self.block(s.orelse)
                self.emit("br label %" + end)
                self.lines.append(end + ":")
            else:
                raise ValueError(ast.dump(s))


def native_object(lib, ir):
    P = C.c_void_p
    S = C.c_char_p
    I = C.c_int

    def api(name, ret, *types):
        f = getattr(lib, "LLVM" + name)
        f.restype = ret
        f.argtypes = list(types)
        return f

    for x in ["TargetInfo", "Target", "TargetMC", "AsmPrinter", "AsmParser"]:
        api("InitializeARM" + x, None)()
    ctx = api("ContextCreate", P)()
    ir_b = ir.encode()
    buf = api("CreateMemoryBufferWithMemoryRangeCopy", P, S, C.c_size_t, S)(ir_b, len(ir_b), b"game")
    mod = P()
    err = S()

    def check(code):
        if code:
            raise RuntimeError(err.value)

    check(api("ParseIRInContext", I, P, P, C.POINTER(P), C.POINTER(S))(ctx, buf, C.byref(mod), C.byref(err)))
    target = P()
    triple = b"armv4t-none-eabi"
    check(api("GetTargetFromTriple", I, S, C.POINTER(P), C.POINTER(S))(triple, C.byref(target), C.byref(err)))
    machine = api("CreateTargetMachine", P, P, S, S, S, I, I, I)(target, triple, b"arm7tdmi", b"", 2, 1, 0)
    options = api("CreatePassBuilderOptions", P)()
    res = api("RunPasses", P, P, S, P, P)(mod, b"default<Os>", machine, options)
    assert not res
    obj = root / "game.o"
    check(api("TargetMachineEmitToFile", I, P, P, S, I, C.POINTER(S))(machine, mod, str(obj).encode(), 1, C.byref(err)))
    data = obj.read_bytes()
    obj.unlink()
    return data


def llvmlite_object(ir):
    from llvmlite import binding as llvm

    llvm.initialize_all_targets()
    llvm.initialize_all_asmprinters()
    module = llvm.parse_assembly(ir)
    module.verify()
    machine = llvm.Target.from_triple(module.triple).create_target_machine(
        cpu="arm7tdmi", reloc="static"
    )
    tuning = llvm.PipelineTuningOptions(speed_level=1)
    tuning.inlining_threshold = 35
    pipeline = llvm.create_pass_builder(machine, tuning)
    pipeline.getModulePassManager().run(module, pipeline)
    return machine.emit_object(module)


ir = 'target triple = "armv4t-none-eabi"\n' + "\n".join("\n".join(Function(n).lines) for n in funcs.values())
try:
    lib = C.CDLL(ctypes.util.find_library("LLVM-15") or "libLLVM.so.15")
except OSError:
    data = llvmlite_object(ir)
else:
    data = native_object(lib, ir)

shoff = struct.unpack_from("<I", data, 32)[0]
size, count, names = struct.unpack_from("<HHH", data, 46)
sections = [struct.unpack_from("<10I", data, shoff + i * size) for i in range(count)]


def section(s):
    return data[s[4] : s[4] + s[5]]


def name(table, i):
    return table[i : table.index(b"\0", i)].decode()


sn = section(sections[names])
mapping = {name(sn, s[0]): i for i, s in enumerate(sections)}
idx = mapping[".text"]
code = bytearray(section(sections[idx]))
symtab = sections[mapping[".symtab"]]
strings = section(sections[symtab[6]])
symbols = list(struct.iter_unpack("<IIIBBH", section(symtab)))
base = 0x80000D0
for s in sections:
    if s[1] == 9 and s[7] == idx:
        for off, info in struct.iter_unpack("<II", section(s)):
            typ = info & 255
            sym = symbols[info >> 8]
            assert sym[5] == idx, (name(strings, sym[0]), typ)
            old = struct.unpack_from("<I", code, off)[0]
            if typ in (28, 29, 1):
                shift = ((old & 0xFFFFFF) + (sym[1] - off) // 4) & 0xFFFFFF
                struct.pack_into("<I", code, off, (old & 0xFF000000) | shift)
            elif typ == 2:
                struct.pack_into("<I", code, off, old + base + sym[1])
            else:
                raise RuntimeError(typ)
entry = next(x[1] for x in symbols if name(strings, x[0]) == "main")
irq_handler = next(x[1] for x in symbols if name(strings, x[0]) == "vblank_irq")
logo = bytes.fromhex("24ffae51699aa2213d84820a84e409ad11248b98c0817f21a352be199309ce2010464a4af82731ec58c7e83382e3cebf85f4df94ce4b09c194568ac01372a7fc9f844d73a3ca9a615897a327fc039876231dc7610304ae56bf38840040a70efdff52fe036f9530f197fbc08560d68025a963be03014e38e2f9a234ffbb3e0344780090cb88113a9465c07c6387f03cafd625e48b380aac7221d4f807")
rom = bytearray(192)
struct.pack_into("<I", rom, 0, 0xEA00002E)
rom[4:160] = logo
rom[160:172] = b"GEMFALL     "
rom[172:176] = b"GFAL"
rom[176:178] = b"H0"
rom[178] = 0x96
rom[189] = (-sum(rom[160:189]) - 0x19) & 255
# main reads the handler address from the last word of the startup block.
rom.extend(struct.pack("<4I", 0xE59FD000, 0xEA000000 + ((base + entry - (0x80000C4 + 8)) // 4), 0x03007E00, base + irq_handler))
assert len(rom) == 208
rom.extend(code)
assert len(rom) < 65536, len(rom)
rom.extend(bytes(65536 - len(rom)))
rom.extend(assets())
minimum = 512 * 1024
cartridge = 1 << (max(len(rom), minimum) - 1).bit_length()
rom.extend(b"\xff" * (cartridge - len(rom)))
(root / "Gemfall.gba").write_bytes(rom)
print("ROM", len(rom), "bytes, code", len(code))
