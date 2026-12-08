package xy.ai.workbench.eclipse;

import java.util.Arrays;
import java.util.function.BooleanSupplier;
import org.eclipse.core.runtime.CoreException;
import org.eclipse.core.runtime.NullProgressMonitor;
import org.eclipse.debug.core.DebugPlugin;
import org.eclipse.debug.core.ILaunch;
import org.eclipse.debug.core.ILaunchConfiguration;
import org.eclipse.debug.core.ILaunchConfigurationType;
import org.eclipse.debug.core.ILaunchConfigurationWorkingCopy;
import org.eclipse.debug.core.ILaunchManager;
import org.eclipse.debug.core.model.IProcess;
import xy.ai.conscious.api.ext.IMCPCLauncher;
import xy.ai.conscious.core.LOG;

public class EclipseMCPCLaucher implements IMCPCLauncher {
  private static final int TIMEOUT = 5000;
  private static final int CONFIGURATION_TIMEOUT = 60000;
  private static final int RESTART_TIMEOUT = 15000;
  private static final int STOP_TIMEOUT = 10000;
  private static final String MCPC_LAUNCH_NAME = "MCPC";

  @Override
  public boolean startMcpcLaunch(ProbeCallback ping) {
    try {
      if (findRunningLaunch() != null)
        return false;
      return launchAndWait(ping, TIMEOUT);
    } catch (InterruptedException e) {
      Thread.currentThread().interrupt();
    } catch (CoreException e) {
      LOG.error("Failed to start MCPC run configuration", e);
    }
    return false;
  }

  @Override
  public void runLaunchConfiguration(String name) {
    try {
      ILaunchManager manager = DebugPlugin.getDefault().getLaunchManager();
      var matches = Arrays.stream(manager.getLaunchConfigurations()).filter(config -> config.getName().equals(name)).toList();
      if (matches.isEmpty())
        throw new IllegalStateException("Launch configuration not found: " + name);
      if (matches.size() > 1)
        throw new IllegalStateException("Launch configuration name is ambiguous: " + name);
      ILaunchConfiguration config = matches.getFirst();
      ILaunch launch = config.launch(ILaunchManager.RUN_MODE, new NullProgressMonitor(), false, false);
      IProcess[] processes = launch.getProcesses();
      if (processes.length == 0)
        throw new IllegalStateException("Launch configuration started no process: " + name);
      try {
        if (!waitUntil(() -> Arrays.stream(processes).allMatch(IProcess::isTerminated), CONFIGURATION_TIMEOUT))
          throw new IllegalStateException("Launch configuration timed out: " + name);
      } catch (InterruptedException | IllegalStateException e) {
        try {
          if (launch.canTerminate())
            launch.terminate();
        } catch (CoreException terminationFailure) {
          e.addSuppressed(terminationFailure);
        }
        throw e;
      }
      for (IProcess process : processes) {
        int exitCode = process.getExitValue();
        if (exitCode != 0)
          throw new IllegalStateException("Launch configuration failed with exit code " + exitCode + ": " + name);
      }
    } catch (CoreException e) {
      throw new IllegalStateException("Launch configuration failed: " + name + ": " + e.getMessage(), e);
    } catch (InterruptedException e) {
      Thread.currentThread().interrupt();
      throw new IllegalStateException("Interrupted while waiting for launch configuration: " + name, e);
    }
  }

  @Override
  public RestartResult restartMcpcLaunch(ProbeCallback ping) {
    try {
      ILaunch running = findRunningLaunch();
      if (running == null)
        return RestartResult.NOT_LAUNCHED;
      running.terminate();
      if (!waitUntil(() -> running.isTerminated() && !ping.ping(), STOP_TIMEOUT)) {
        LOG.error("MCPC did not stop in time");
        return RestartResult.FAILED;
      }
      return launchAndWait(ping, RESTART_TIMEOUT) ? RestartResult.RESTARTED : RestartResult.FAILED;
    } catch (InterruptedException e) {
      Thread.currentThread().interrupt();
    } catch (CoreException e) {
      LOG.error("Failed to restart MCPC run configuration", e);
    }
    return RestartResult.FAILED;
  }

  private ILaunch findRunningLaunch() {
    for (ILaunch l : DebugPlugin.getDefault().getLaunchManager().getLaunches()) {
      ILaunchConfiguration c = l.getLaunchConfiguration();
      if (c != null && MCPC_LAUNCH_NAME.equals(c.getName()) && !l.isTerminated())
        return l;
    }
    return null;
  }

  private boolean launchAndWait(ProbeCallback ping, int timeout) throws CoreException, InterruptedException {
    ILaunchManager lm = DebugPlugin.getDefault().getLaunchManager();
    ILaunchConfiguration cfg = null;
    for (ILaunchConfiguration c : lm.getLaunchConfigurations()) {
      if (MCPC_LAUNCH_NAME.equals(c.getName())) {
        cfg = c;
        break;
      }
    }
    if (cfg == null) {
      ILaunchConfigurationType type = lm.getLaunchConfigurationType("org.eclipse.ui.externaltools.ProgramLaunchConfigurationType");
      ILaunchConfigurationWorkingCopy wc = type.newInstance(null, MCPC_LAUNCH_NAME);
      String dir = "/home/user/xyan/xy.ai.workbench/mcpc";
      wc.setAttribute("org.eclipse.ui.externaltools.ATTR_LOCATION", "/usr/bin/bash");
      wc.setAttribute("org.eclipse.ui.externaltools.ATTR_TOOL_ARGUMENTS", "-lc \"" + dir + "/start.sh\"");
      wc.setAttribute("org.eclipse.ui.externaltools.ATTR_WORKING_DIRECTORY", dir);
      wc.setAttribute("org.eclipse.ui.externaltools.ATTR_LAUNCH_CONFIGURATION_BUILD_SCOPE", "${none}");
      wc.setAttribute("org.eclipse.debug.core.environmentVariables", java.util.Map.of("TERM", "xterm-256color"));
      cfg = wc.doSave();
    }
    cfg.launch(ILaunchManager.RUN_MODE, new NullProgressMonitor());
    return waitUntil(ping::ping, timeout);
  }

  private static boolean waitUntil(BooleanSupplier condition, int timeout) throws InterruptedException {
    long end = System.currentTimeMillis() + timeout;
    while (System.currentTimeMillis() < end) {
      if (condition.getAsBoolean())
        return true;
      Thread.sleep(250);
    }
    return false;
  }
}
