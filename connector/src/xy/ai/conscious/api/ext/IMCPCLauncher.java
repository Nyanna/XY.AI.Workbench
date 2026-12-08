package xy.ai.conscious.api.ext;


public interface IMCPCLauncher {

  boolean startMcpcLaunch(ProbeCallback ping);

  void runLaunchConfiguration(String name);

  enum RestartResult {

    RESTARTED,
    /**
     * No launch started by this instance is running, so there is nothing to restart.
     */
    NOT_LAUNCHED,
    FAILED
  }

  /**
   * Terminates the launch started by this instance and starts it again.
   */
  RestartResult restartMcpcLaunch(ProbeCallback ping);

  public static interface ProbeCallback {

    boolean ping();
  }
}
