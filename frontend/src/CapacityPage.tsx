import { Alert, Badge, Group, Loader, Progress, Stack, Table, Text, Title, Tooltip } from '@mantine/core';
import { useQuery } from '@tanstack/react-query';
import { useState } from 'react';
import { axiosInstance, httpErrorToHuman } from '@/api/axios.ts';
import AdminContentContainer from '@/elements/containers/AdminContentContainer.tsx';
import Card from '@/elements/data-display/Card.tsx';

interface ServerCapacity {
  uuid: string;
  name: string;
  memory_limit: number;
  disk_limit: number;
  memory_used: number | null;
  disk_used: number | null;
  state: string | null;
}

interface NodeCapacity {
  uuid: string;
  name: string;
  memory: number;
  disk: number;
  memory_allocated: number;
  disk_allocated: number;
  memory_used: number | null;
  disk_used: number | null;
  host_memory_total: number | null;
  host_memory_used: number | null;
  reachable: boolean;
  servers: ServerCapacity[];
}

const formatMiB = (mib: number | null | undefined): string => {
  if (mib === null || mib === undefined) return '—';
  if (mib >= 1024 * 1024) return `${(mib / 1024 / 1024).toFixed(1)} TiB`;
  if (mib >= 1024) return `${(mib / 1024).toFixed(1)} GiB`;
  return `${Math.round(mib)} MiB`;
};

const percent = (part: number | null | undefined, whole: number): number =>
  part === null || part === undefined || whole <= 0 ? 0 : (part / whole) * 100;

const allocationColour = (pct: number): string => (pct > 100 ? 'red' : pct > 85 ? 'yellow' : 'teal');

function Meter({
  label,
  capacity,
  allocated,
  used,
}: {
  label: string;
  capacity: number;
  allocated: number;
  used: number | null;
}) {
  const allocatedPct = percent(allocated, capacity);
  const usedPct = percent(used, capacity);

  return (
    <Stack gap={4}>
      <Group justify='space-between'>
        <Text fw={600}>{label}</Text>
        <Text size='sm' c='dimmed'>
          {formatMiB(used)} used · {formatMiB(allocated)} allocated · {formatMiB(capacity)} capacity
        </Text>
      </Group>
      <Tooltip label={`Allocated: ${allocatedPct.toFixed(0)}% of capacity`}>
        <Progress value={Math.min(allocatedPct, 100)} color={allocationColour(allocatedPct)} size='lg' />
      </Tooltip>
      <Tooltip label={`Actually used: ${usedPct.toFixed(0)}% of capacity`}>
        <Progress value={Math.min(usedPct, 100)} color='blue' size='sm' />
      </Tooltip>
      {allocatedPct > 100 && (
        <Text size='xs' c='red'>
          Overallocated by {formatMiB(allocated - capacity)} ({allocatedPct.toFixed(0)}% of capacity)
        </Text>
      )}
    </Stack>
  );
}

function NodeCard({ node }: { node: NodeCapacity }) {
  return (
    <Card>
      <Stack>
        <Group justify='space-between'>
          <Title order={3}>{node.name}</Title>
          <Group gap='xs'>
            {node.host_memory_total !== null && (
              <Badge variant='light'>
                Host RAM: {formatMiB(node.host_memory_used)} / {formatMiB(node.host_memory_total)}
              </Badge>
            )}
            <Badge color={node.reachable ? 'teal' : 'red'} variant='light'>
              {node.reachable ? 'Wings online' : 'Wings unreachable'}
            </Badge>
          </Group>
        </Group>

        <Meter label='Memory' capacity={node.memory} allocated={node.memory_allocated} used={node.memory_used} />
        <Meter label='Disk' capacity={node.disk} allocated={node.disk_allocated} used={node.disk_used} />

        <Table striped highlightOnHover>
          <Table.Thead>
            <Table.Tr>
              <Table.Th>Server</Table.Th>
              <Table.Th>State</Table.Th>
              <Table.Th>Memory used / limit</Table.Th>
              <Table.Th>Disk used / limit</Table.Th>
            </Table.Tr>
          </Table.Thead>
          <Table.Tbody>
            {node.servers.map((server) => (
              <Table.Tr key={server.uuid}>
                <Table.Td>
                  <a href={`/admin/servers/${server.uuid}`}>{server.name}</a>
                </Table.Td>
                <Table.Td>
                  <Badge variant='dot' color={server.state === 'running' ? 'teal' : 'gray'}>
                    {server.state ?? 'unknown'}
                  </Badge>
                </Table.Td>
                <Table.Td>
                  {formatMiB(server.memory_used)} /{' '}
                  {server.memory_limit === 0 ? 'unlimited' : formatMiB(server.memory_limit)}
                </Table.Td>
                <Table.Td>
                  {formatMiB(server.disk_used)} / {server.disk_limit === 0 ? 'unlimited' : formatMiB(server.disk_limit)}
                </Table.Td>
              </Table.Tr>
            ))}
          </Table.Tbody>
        </Table>
      </Stack>
    </Card>
  );
}

export default function CapacityPage() {
  const [search, setSearch] = useState('');

  const { data, error, isLoading } = useQuery({
    queryKey: ['dev.tylerbravin.capacity'],
    queryFn: async () => {
      const { data } = await axiosInstance.get('/api/admin/extensions/dev.tylerbravin.capacity');
      return data.nodes as NodeCapacity[];
    },
    refetchInterval: 30_000,
  });

  const nodes = (data ?? []).map((node) => ({
    ...node,
    servers: node.servers.filter((s) => s.name.toLowerCase().includes(search.toLowerCase())),
  }));

  return (
    <AdminContentContainer
      title='Node Capacity'
      subtitle='Allocated limits vs live usage per node. Refreshes every 30 seconds.'
      search={search}
      setSearch={setSearch}
    >
      {isLoading ? (
        <Loader />
      ) : error ? (
        <Alert color='red'>{httpErrorToHuman(error)}</Alert>
      ) : (
        <Stack>
          {nodes.map((node) => (
            <NodeCard key={node.uuid} node={node} />
          ))}
        </Stack>
      )}
    </AdminContentContainer>
  );
}
