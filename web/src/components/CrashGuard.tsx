import { Component, type ReactNode } from 'react';
import { CrashScreen } from './CrashScreen.tsx';

/** Without it an error in one component would leave an empty window. */
export class CrashGuard extends Component<{ children: ReactNode }, { hasCrashed: boolean }> {
  override state = { hasCrashed: false };

  static getDerivedStateFromError() {
    return { hasCrashed: true };
  }

  override render(): ReactNode {
    return this.state.hasCrashed ? <CrashScreen /> : this.props.children;
  }
}
