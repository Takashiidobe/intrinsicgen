#!/usr/bin/env python3
"""
Exporter script for RISC-V vector intrinsics following riscv.md.
Hooks into upstream rvv-intrinsic-generator and exports fully expanded
function records and metadata to structured JSON IR.
"""

import argparse
import json
import os
import sys

def setup_import_path(rvv_dir=None):
    candidates = []
    if rvv_dir:
        candidates.append(rvv_dir)
        candidates.append(os.path.join(rvv_dir, "rvv_intrinsic_gen"))
    if "RVV_GEN_DIR" in os.environ:
        candidates.append(os.environ["RVV_GEN_DIR"])
        candidates.append(os.path.join(os.environ["RVV_GEN_DIR"], "rvv_intrinsic_gen"))

    base_dir = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    candidates.extend([
        os.path.join(base_dir, "rvv-intrinsic-generator", "rvv_intrinsic_gen"),
        os.path.join(base_dir, "rvv-intrinsic-generator"),
        os.path.join(base_dir, "vendor", "riscv-rvv-intrinsic-doc", "rvv-intrinsic-generator", "rvv_intrinsic_gen"),
        os.path.join(base_dir, "vendor", "riscv-rvv-intrinsic-doc", "rvv-intrinsic-generator"),
        "/tmp/riscv-rvv-intrinsic-doc/rvv-intrinsic-generator/rvv_intrinsic_gen",
        "/tmp/riscv-rvv-intrinsic-doc/rvv-intrinsic-generator",
    ])

    for c in candidates:
        if os.path.exists(c) and c not in sys.path:
            sys.path.insert(0, c)

setup_import_path()

try:
    from generator import Generator
    import inst
    import vector_crypto_inst
    try:
        import bfloat16_inst
        HAS_BFLOAT16 = True
    except ImportError:
        HAS_BFLOAT16 = False
except ImportError as e:
    sys.stderr.write(f"Error importing rvv_intrinsic_gen: {e}\n")
    sys.stderr.write("Please specify the path to rvv-intrinsic-generator with --rvv-dir or set RVV_GEN_DIR.\n")
    sys.exit(1)


class IrGenerator(Generator):
    """
    Custom generator that captures fully expanded RVV intrinsics and metadata into structured IR.
    """

    def __init__(self, include_generics=False):
        super().__init__()
        self.intrinsics = []
        self.current_group = None
        self.include_generics = include_generics
        self._generic_map = {}

    def start_group(self, group_name):
        self.current_group = group_name

    def write(self, text):
        pass

    def write_title(self, text, link):
        pass

    def inst_group_prologue(self):
        pass

    def inst_group_epilogue(self):
        pass

    def func(self, inst_info, name, return_type, **parameters):
        concrete_name = self.func_name(name)
        can_overload = self.is_support_overloaded(name, **parameters)

        overloaded_name = None
        if can_overload:
            ov = self.get_overloaded_op_name(name)
            if not ov.startswith("__riscv_"):
                ov = self.func_name(ov)
            overloaded_name = ov

        mem_type_str = None
        if hasattr(inst_info, "mem_type") and inst_info.mem_type is not None:
            mem_type_str = str(inst_info.mem_type).replace("MemType.", "").lower()

        # Format LMUL cleanly (e.g. '1' -> 'm1', 'f2' -> 'mf2')
        lmul_val = str(inst_info.LMUL)
        if lmul_val.startswith("f"):
            lmul_clean = "m" + lmul_val
        elif lmul_val in ("1", "2", "4", "8"):
            lmul_clean = "m" + lmul_val
        else:
            lmul_clean = lmul_val

        param_list = [
            {
                "name": p_name,
                "type": str(p_ty),
            }
            for p_name, p_ty in parameters.items()
        ]

        required_exts = inst_info.get_required_exts() if hasattr(inst_info, "get_required_exts") else []

        intrinsic_record = {
            "name": concrete_name,
            "return_type": str(return_type),
            "parameters": param_list,
            "header": "riscv_vector.h",
            "required_extensions": required_exts,
            "architecture": "riscv",
            "family": "rvv",
            "sew": inst_info.SEW,
            "lmul": lmul_clean,
            "operation": inst_info.OP,
            "nf": inst_info.NF,
            "group": self.current_group,
            "memory_type": mem_type_str,
            "extra_attributes": inst_info.extra_attr if hasattr(inst_info, "extra_attr") else None,
            "is_overloaded": False,
            "overloaded_name": overloaded_name,
        }

        self.intrinsics.append(intrinsic_record)

        if self.include_generics and overloaded_name:
            # Also record generic/overloaded variant
            generic_key = (overloaded_name, str(return_type), tuple((p["name"], p["type"]) for p in param_list))
            if generic_key not in self._generic_map:
                generic_record = dict(intrinsic_record)
                generic_record["name"] = overloaded_name
                generic_record["is_overloaded"] = True
                generic_record["concrete_name"] = concrete_name
                self._generic_map[generic_key] = generic_record


def export_riscv_ir(output_path, include_generics=False):
    g = IrGenerator(include_generics=include_generics)

    inst.gen(g)
    vector_crypto_inst.gen(g)
    if HAS_BFLOAT16:
        bfloat16_inst.gen(g)

    all_intrinsics = list(g.intrinsics)
    if include_generics:
        all_intrinsics.extend(g._generic_map.values())

    os.makedirs(os.path.dirname(os.path.abspath(output_path)), exist_ok=True)
    with open(output_path, "w", encoding="utf-8") as f:
        json.dump(all_intrinsics, f, indent=2)

    print(f"Exported {len(all_intrinsics)} intrinsics to {output_path}")


def main():
    parser = argparse.ArgumentParser(description="Export RISC-V RVV intrinsics to IR JSON")
    parser.add_argument("--out", "-o", default="data/riscv_vector.json", help="Output JSON path")
    parser.add_argument("--rvv-dir", help="Path to rvv-intrinsic-generator")
    parser.add_argument("--include-generics", action="store_true", help="Include overloaded/generic intrinsic definitions")
    args = parser.parse_args()

    if args.rvv_dir:
        setup_import_path(args.rvv_dir)

    export_riscv_ir(args.out, include_generics=args.include_generics)


if __name__ == "__main__":
    main()
