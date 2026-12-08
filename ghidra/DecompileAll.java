import java.io.File;
import java.io.PrintWriter;

import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.data.StringDataInstance;
import ghidra.program.model.listing.Data;
import ghidra.program.model.listing.DataIterator;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.FunctionIterator;
import ghidra.program.model.symbol.Symbol;
import ghidra.program.model.symbol.SymbolIterator;

public class DecompileAll extends GhidraScript {
    @Override
    public void run() throws Exception {
        String outDir = getScriptArgs()[0];
        DecompInterface ifc = new DecompInterface();
        ifc.openProgram(currentProgram);

        try (PrintWriter out = new PrintWriter(new File(outDir, "decompiled.c"))) {
            FunctionIterator it = currentProgram.getFunctionManager().getFunctions(true);
            while (it.hasNext()) {
                Function f = it.next();
                out.println("// ===== " + f.getName() + " @ " + f.getEntryPoint() +
                        " size=" + f.getBody().getNumAddresses() +
                        (f.isThunk() ? " (thunk)" : "") + " =====");
                if (f.isThunk() || f.isExternal()) {
                    continue;
                }
                DecompileResults res = ifc.decompileFunction(f, 120, monitor);
                if (res.decompileCompleted()) {
                    out.println(res.getDecompiledFunction().getC());
                } else {
                    out.println("// decompile failed: " + res.getErrorMessage());
                }
            }
        }

        try (PrintWriter out = new PrintWriter(new File(outDir, "strings.txt"))) {
            DataIterator dit = currentProgram.getListing().getDefinedData(true);
            while (dit.hasNext()) {
                Data d = dit.next();
                StringDataInstance s = StringDataInstance.getStringDataInstance(d);
                if (s != null && s != StringDataInstance.NULL_INSTANCE && s.getStringValue() != null) {
                    out.println(d.getAddress() + "\t" +
                            s.getStringValue().replace("\n", "\\n").replace("\t", "\\t"));
                }
            }
        }

        try (PrintWriter out = new PrintWriter(new File(outDir, "symbols.txt"))) {
            SymbolIterator sit = currentProgram.getSymbolTable().getAllSymbols(true);
            while (sit.hasNext()) {
                Symbol s = sit.next();
                out.println(s.getAddress() + "\t" + s.getSymbolType() + "\t" + s.getName());
            }
        }
    }
}
