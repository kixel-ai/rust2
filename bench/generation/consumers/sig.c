/* The same after the signature edit, with a floor of 9. */
#include <inttypes.h>
#include <stdio.h>

#include "moq.h"

int main(void) {
	if (moq_contract() != MOQ_CONTRACT) {
		fprintf(stderr, "the library is not the header's\n");
		return 1;
	}
	moq_stats_Traffic traffic = moq_stats_Traffic_default();
	moq_net_stats_Traffic_broadcasts_started_set(&traffic, 5);
	moq_net_stats_Traffic_broadcasts_ended_set(&traffic, 2);
	printf("%" PRIu64 "\n", moq_net_stats_Traffic_active_broadcasts(&traffic, 9));
	return 0;
}
