using UnrealBuildTool;
using System.IO;
public class EngineBridge : ModuleRules {
    public EngineBridge(ReadOnlyTargetRules Target) : base(Target) {
        PCHUsage = PCHUsageMode.UseExplicitOrSharedPCHs;
        PublicDependencyModuleNames.AddRange(new[] {"Core", "CoreUObject", "Engine"});
        string Root = Path.GetFullPath(Path.Combine(PluginDirectory, "../../.."));
        PublicSystemIncludePaths.AddRange(new[] {
            Path.Combine(Root, "kernel/crates/civ-ffi/include"),
            Path.Combine(Root, "kernel/crates/civ-schema/cpp"),
            Path.Combine(Root, "commons/cpp/include"),
            Path.Combine(Root, "commons/cpp/third_party/flatbuffers/include")
        });
        RuntimeDependencies.Add("$(TargetOutputDir)/tce_kernel.dll", Path.Combine(Root, "dist/tce_kernel/x86_64-pc-windows-msvc/tce_kernel.dll"));
        RuntimeDependencies.Add("$(ProjectDir)/Data/content/...", Path.Combine(Root, "content/..."), StagedFileType.NonUFS);
        // UBT wildcard copies skip even ordinary OneDrive files carrying a
        // reparse tag. Register each Vite output explicitly, excluding links.
        string Web = Path.Combine(Root, "web/dist");
        ExternalDependencies.Add(Path.Combine(Web, "index.html"));
        if (Directory.Exists(Web)) AddWebFiles(Web, Web);
    }

    void AddWebFiles(string Web, string DirectoryPath) {
        foreach (FileSystemInfo Entry in new DirectoryInfo(DirectoryPath).EnumerateFileSystemInfos()) {
            if (Entry.LinkTarget != null)
                throw new BuildException("Unexpected link in web output: " + Entry.FullName);
            if (Entry is DirectoryInfo)
                AddWebFiles(Web, Entry.FullName);
            else
                RuntimeDependencies.Add("$(ProjectDir)/Data/web/" + Path.GetRelativePath(Web, Entry.FullName),
                    Entry.FullName, StagedFileType.NonUFS);
        }
    }
}
