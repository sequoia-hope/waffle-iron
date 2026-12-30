// occt_boolean — dev-only OpenCASCADE (OCCT) boolean oracle for kernel 1.0
// gate 1.4 (docs/kernel_1_0.md §1). OCCT is a BLACK BOX here: we call its
// public entry points and never read its source.
//
//   occt_boolean <union|cut|intersect> <a.step> <b.step>
//                [--ours <result.step>] [--evidence]
//
// prints ONE JSON object on stdout (schema: occt_boolean.tcl, README.md) and
// exits 0 whenever that object was produced — an OCCT boolean failure is data
// in the object (`boolean.has_errors`), not an exit code. Exit 2 = usage,
// 3 = a missing resource file next to the binary.
//
// HOW IT REACHES OCCT. The machine this was built on carries OCCT 7.9's
// runtime libraries and the Draw Test Harness development files, but not the
// modeling headers (BRepAlgoAPI_*.hxx, BRepGProp.hxx, …: the
// libocct-{foundation,modeling-data,modeling-algorithms,data-exchange}-dev
// packages are not installed), so a program calling BRepAlgoAPI directly
// cannot be compiled. This host therefore starts OCCT's own Draw Test
// Harness in batch mode and runs occt_boolean.tcl, which drives the same
// algorithms through Draw's documented commands (bfuse/bcut/bcommon for the
// Boolean Operations, checkshape for the shape checker, vprops/sprops for
// global properties, testreadstep for the STEP reader).
//
// The three declarations below restate, verbatim in signature, public
// declarations of the installed headers Draw_Main.hxx, Draw.hxx and
// DBRep.hxx. Those headers cannot be #included because the headers THEY
// include belong to the missing packages.

#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <unistd.h>

class Draw_Interpretor;

// Draw_Main.hxx: Standard_Integer Draw_Main(Standard_Integer, Standard_PCharacter[], const FDraw_InitAppli)
int Draw_Main(int argc, char* argv[], void (*init)(Draw_Interpretor&));

// Draw.hxx: static void Draw::Commands(Draw_Interpretor&)  — registers `pload` among others.
class Draw
{
public:
  static void Commands(Draw_Interpretor& theCommands);
};

// DBRep.hxx: static void DBRep::BasicCommands(Draw_Interpretor&)
class DBRep
{
public:
  static void BasicCommands(Draw_Interpretor& theCommands);
};

static void initAppli(Draw_Interpretor& di)
{
  Draw::Commands(di);
  DBRep::BasicCommands(di);
}

static int usage()
{
  std::fprintf(stderr,
               "usage: occt_boolean <union|cut|intersect> <a.step> <b.step>"
               " [--ours <result.step>] [--evidence]\n");
  return 2;
}

static std::string exeDir()
{
  char    buf[4096];
  ssize_t n = readlink("/proc/self/exe", buf, sizeof(buf) - 1);
  if (n <= 0)
    return ".";
  buf[n] = '\0';
  std::string p(buf);
  size_t      slash = p.rfind('/');
  return slash == std::string::npos ? "." : p.substr(0, slash);
}

int main(int argc, char* argv[])
{
  if (argc < 4)
    return usage();
  const std::string op = argv[1];
  if (op != "union" && op != "cut" && op != "intersect")
    return usage();
  const char* ours            = nullptr;
  bool        evidence = false;
  for (int i = 4; i < argc; ++i)
  {
    if (std::strcmp(argv[i], "--ours") == 0 && i + 1 < argc)
      ours = argv[++i];
    else if (std::strcmp(argv[i], "--evidence") == 0)
      evidence = true;
    else
      return usage();
  }

  // Resource files live next to the binary (scripts/build_occt_sidecar.sh
  // puts them there); OCCT_BOOLEAN_RESOURCES overrides.
  const char*       res_env = std::getenv("OCCT_BOOLEAN_RESOURCES");
  const std::string res     = res_env ? std::string(res_env) : exeDir();
  const std::string script  = res + "/occt_boolean.tcl";
  const std::string plugin  = res + "/DrawPlugin";
  if (access(script.c_str(), R_OK) != 0 || access(plugin.c_str(), R_OK) != 0)
  {
    std::fprintf(stderr, "occt_boolean: missing %s or %s\n", script.c_str(), plugin.c_str());
    return 3;
  }

  setenv("OCCT_BOOLEAN_OP", op.c_str(), 1);
  setenv("OCCT_BOOLEAN_A", argv[2], 1);
  setenv("OCCT_BOOLEAN_B", argv[3], 1);
  if (ours)
    setenv("OCCT_BOOLEAN_OURS", ours, 1);
  else
    unsetenv("OCCT_BOOLEAN_OURS");
  if (evidence)
    setenv("OCCT_BOOLEAN_EVIDENCE", "1", 1);
  else
    unsetenv("OCCT_BOOLEAN_EVIDENCE");
  // `pload -DrawPlugin` finds its plugin map through this variable.
  setenv("CSF_DrawPluginDefaults", res.c_str(), 1);

  // Draw and the STEP translator write progress text to stdout. Keep stdout
  // for the JSON object alone: hand the script a private descriptor for it
  // and point descriptor 1 at stderr.
  std::fflush(stdout);
  const int json_fd = dup(STDOUT_FILENO);
  if (json_fd < 0 || dup2(STDERR_FILENO, STDOUT_FILENO) < 0)
  {
    std::perror("occt_boolean: dup");
    return 3;
  }
  setenv("OCCT_BOOLEAN_OUT_FD", std::to_string(json_fd).c_str(), 1);

  std::string a0 = "occt_boolean", a1 = "-b", a2 = "-f";
  std::string a3 = script;
  char*       dargv[] = {a0.data(), a1.data(), a2.data(), a3.data(), nullptr};
  return Draw_Main(4, dargv, initAppli);
}
