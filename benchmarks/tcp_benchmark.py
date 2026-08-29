import socket
import statistics
import time
from concurrent.futures import ThreadPoolExecutor

HOST = "127.0.0.1"
PORT = 7000

TOTAL_REQUESTS = 1000
CONCURRENCY = 50


def send_request():
    start = time.perf_counter()

    with socket.create_connection((HOST, PORT), timeout=5) as sock:
        sock.sendall(b"hello\n")
        response = sock.recv(1024)

    elapsed = time.perf_counter() - start

    if not response:
        raise RuntimeError("Empty response")

    return elapsed


def percentile(values, percentile):
    values = sorted(values)
    index = int(len(values) * percentile / 100)
    index = min(index, len(values) - 1)
    return values[index]


def run_benchmark():
    print("TCP Load Balancer Benchmark")
    print("----------------------------")
    print(f"Target:       {HOST}:{PORT}")
    print(f"Requests:     {TOTAL_REQUESTS}")
    print(f"Concurrency:  {CONCURRENCY}")
    print()

    start = time.perf_counter()

    with ThreadPoolExecutor(max_workers=CONCURRENCY) as executor:
        latencies = list(
            executor.map(
                lambda _: send_request(),
                range(TOTAL_REQUESTS),
            )
        )

    total_time = time.perf_counter() - start

    requests_per_second = TOTAL_REQUESTS / total_time
    average_latency = statistics.mean(latencies)
    p95_latency = percentile(latencies, 95)

    print(f"Total time:       {total_time:.3f} s")
    print(f"Requests/sec:     {requests_per_second:.2f}")
    print(f"Average latency:  {average_latency * 1000:.2f} ms")
    print(f"P95 latency:      {p95_latency * 1000:.2f} ms")


if __name__ == "__main__":
    run_benchmark()
