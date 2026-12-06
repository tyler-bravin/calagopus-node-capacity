import { faGaugeHigh } from '@fortawesome/free-solid-svg-icons';
import { Extension, ExtensionContext } from 'shared';
import CapacityPage from './CapacityPage.tsx';

class DevTylerbravinCapacityExtension extends Extension {
  public cardConfigurationPage: React.FC | null = null;
  public cardComponent: React.FC | null = null;

  public initialize(ctx: ExtensionContext): void {
    ctx.extensionRegistry.enterRoutes((routes) =>
      routes.addAdminRoute({
        name: () => 'Node Capacity',
        icon: faGaugeHigh,
        path: '/capacity',
        element: CapacityPage,
        permission: ['nodes.read'],
        category: 'infrastructure',
      }),
    );
  }
}

export default new DevTylerbravinCapacityExtension();
